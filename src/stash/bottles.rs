//! Adding, changing and removing bottles, and moving one between Sealed, Open and Finished (`docs/product/decisions.md`
//! I and K).
//!
//! A date that can't be right fails with a message for its field: `purchase_date`, `opened_on` or `finished_on`.

use laravel::db::{self, Raw};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use laravel::validation::{InvalidInput, Validate};

use crate::models::{Bottle, BottleStatus, Product, ShelfState, User};
use crate::photos;
use crate::stash::{NewBottles, dates, lock, releases, shelf, stoppers};

pub struct Added {
    pub bottles: Vec<Bottle>,
    /// `Some(Wishlist)` means they found one they were looking for. `None` means it wasn't on the shelf.
    pub state_before: Option<ShelfState>,
}

pub struct Finished {
    pub bottle: Bottle,
    /// No sealed or open bottle is left, so the bourbon moved to Tasted. `undo` moves it back.
    pub was_last: bool,
}

/// The "Change this bottle" form.
#[derive(Clone, Debug)]
pub struct Changes {
    /// Everything but `count` and `shown_newest`.
    pub details: NewBottles,
    /// `None` means the store price counts.
    pub own_value: Option<Decimal>,
    /// Ignored for a sealed bottle. Empty is right for a finished one that was never opened.
    pub opened_on: Option<Date>,
    /// Ignored unless the bottle is finished.
    pub finished_on: Option<Date>,
}

pub struct Removed {
    pub product_id: u64,
    /// `None` means the bourbon is off the shelf.
    pub state: Option<ShelfState>,
}

/// Adds sealed bottles, which makes the bourbon Owned. `None` if it was merged into another one, or if the form was
/// sent before (`NewBottles::shown_newest`).
pub async fn add(user: &User, product_id: u64, new: &NewBottles) -> laravel::Result<Option<Added>> {
    new.validate().await?;
    if let Some(problem) = new.purchase_date.and_then(dates::problem) {
        return Err(invalid("purchase_date", problem));
    }

    db::transaction(async |_| {
        let Some(product) = lock::bourbon(user, product_id).await? else {
            return Ok(None);
        };
        if let Some(shown) = new.shown_newest
            && newest(user, product_id).await? != shown
        {
            return Ok(None);
        }
        releases::check(product_id, new.release_id).await?;
        stoppers::check(&product, new)?;

        let state_before = shelf::entry(user, product_id).await?.map(|entry| entry.state);
        let mut bottles = Vec::new();
        for _ in 0..new.count {
            let bottle = create!(Bottle {
                user: user,
                product: &product,
                release_id: new.release_id,
                price: new.price.clone(),
                store: new.store.as_deref(),
                purchase_date: new.purchase_date,
                size_ml: new.size_ml,
                stopper_letter: new.stopper_letter,
            })
            .await?;
            bottles.push(bottle);
        }
        shelf::settle(user, product_id).await?;
        Ok(Some(Added { bottles, state_before }))
    })
    .await
}

/// The id of someone's newest bottle of a bourbon, 0 for none.
pub async fn newest(user: &User, product_id: u64) -> laravel::Result<u64> {
    let bottles = user.bottles().filter(Bottle::product_id.eq(product_id));
    Ok(bottles.max(Bottle::id).await?.unwrap_or(0))
}

/// Saves the "Change this bottle" form. `None` if the bottle isn't how the page showed it any more: `shown` is the
/// `updated_at` it had.
pub async fn change(
    user: &User,
    bottle_id: u64,
    shown: Option<Timestamp>,
    changes: &Changes,
) -> laravel::Result<Option<Bottle>> {
    let details = &changes.details;
    details.validate().await?;

    db::transaction(async |_| {
        let mut bottle = lock::bottle(user, bottle_id).await?;
        let mut changed = bottle.clone();
        changed.release_id = details.release_id;
        changed.price.clone_from(&details.price);
        changed.own_value.clone_from(&changes.own_value);
        changed.store.clone_from(&details.store);
        changed.purchase_date = details.purchase_date;
        changed.size_ml = details.size_ml;
        changed.stopper_letter = details.stopper_letter;
        changed.opened_on = changes.opened_on.filter(|_| bottle.status != BottleStatus::Sealed);
        changed.finished_on = changes.finished_on.filter(|_| bottle.status == BottleStatus::Finished);
        if shown != Some(bottle.updated_at) {
            // The same form sent twice: the first time saved it.
            return Ok(is_same(&bottle, &changed).then_some(bottle));
        }

        releases::check(bottle.product_id, changed.release_id).await?;
        stoppers::check(&Product::find_or_fail(bottle.product_id).await?, details)?;
        check_dates(&changed)?;

        update!(bottle {
            release_id: changed.release_id,
            price: changed.price,
            own_value: changed.own_value,
            store: changed.store,
            purchase_date: changed.purchase_date,
            size_ml: changed.size_ml,
            stopper_letter: changed.stopper_letter,
            opened_on: changed.opened_on,
            finished_on: changed.finished_on,
        })
        .await?;
        Ok(Some(bottle))
    })
    .await
}

/// Deletes a bottle for good, and puts the bourbon back to how it was before it. `None` if the bottle isn't how the
/// page showed it any more: `shown` is the `updated_at` it had.
pub async fn remove(user: &User, bottle_id: u64, shown: Option<Timestamp>) -> laravel::Result<Option<Removed>> {
    let removed = db::transaction(async |_| {
        let bottle = lock::bottle(user, bottle_id).await?;
        if shown != Some(bottle.updated_at) {
            return Ok(None);
        }

        let product_id = bottle.product_id;
        photos::leave_bottle(user, bottle_id).await?;
        bottle.delete().await?;
        let state = shelf::settle_removal(user, product_id).await?;
        Ok(Some(Removed { product_id, state }))
    })
    .await?;
    photos::clean_up_soon();
    Ok(removed)
}

/// Opens a sealed bottle. `None` if it isn't sealed any more, unless a double tap opened it on that same day already.
pub async fn open(user: &User, bottle_id: u64, opened_on: Date) -> laravel::Result<Option<Bottle>> {
    db::transaction(async |_| {
        let mut bottle = lock::bottle(user, bottle_id).await?;
        if bottle.status != BottleStatus::Sealed {
            let already = bottle.status == BottleStatus::Open && bottle.opened_on == Some(opened_on);
            return Ok(already.then_some(bottle));
        }
        if let Some(problem) = opening_problem(&bottle, opened_on) {
            return Err(invalid("opened_on", problem));
        }

        update!(bottle {
            status: BottleStatus::Open,
            opened_on: opened_on
        })
        .await?;
        shelf::settle(user, bottle.product_id).await?;
        Ok(Some(bottle))
    })
    .await
}

/// Finishes an open bottle, or a sealed one that was given away. `shown` is the status the page showed: `None` comes
/// back if it's another one now, unless a double tap finished it on that same day already.
pub async fn finish(
    user: &User,
    bottle_id: u64,
    shown: BottleStatus,
    finished_on: Date,
) -> laravel::Result<Option<Finished>> {
    db::transaction(async |_| {
        let mut bottle = lock::bottle(user, bottle_id).await?;
        let already = bottle.status == BottleStatus::Finished && bottle.finished_on == Some(finished_on);
        if !already {
            if bottle.status != shown || bottle.status == BottleStatus::Finished {
                return Ok(None);
            }
            if let Some(problem) = finishing_problem(&bottle, finished_on) {
                return Err(invalid("finished_on", problem));
            }
            update!(bottle {
                status: BottleStatus::Finished,
                finished_on: finished_on
            })
            .await?;
        }
        let entry = shelf::settle(user, bottle.product_id).await?;
        Ok(Some(Finished {
            bottle,
            was_last: entry.state != ShelfState::Owned,
        }))
    })
    .await
}

/// Takes back the last move and clears its date: Finished to Open, or to Sealed if it was never opened, and Open to
/// Sealed. `shown` is the status the page showed: `None` comes back if it's another one now, or if it's sealed.
pub async fn undo(user: &User, bottle_id: u64, shown: BottleStatus) -> laravel::Result<Option<Bottle>> {
    db::transaction(async |_| {
        let mut bottle = lock::bottle(user, bottle_id).await?;
        if bottle.status != shown {
            return Ok(None);
        }

        match (bottle.status, bottle.opened_on) {
            (BottleStatus::Sealed, _) => return Ok(None),
            (BottleStatus::Finished, Some(_)) => {
                update!(bottle {
                    status: BottleStatus::Open,
                    finished_on: None
                })
                .await?;
            }
            (BottleStatus::Finished, None) | (BottleStatus::Open, _) => {
                update!(bottle {
                    status: BottleStatus::Sealed,
                    opened_on: None,
                    finished_on: None
                })
                .await?;
            }
        }
        shelf::settle(user, bottle.product_id).await?;
        Ok(Some(bottle))
    })
    .await
}

/// The order of someone's bottles: open, then sealed, then finished.
pub fn open_first() -> Raw {
    db::raw!("case bottles.status when 'open' then 0 when 'sealed' then 1 else 2 end")
}

fn opening_problem(bottle: &Bottle, opened_on: Date) -> Option<&'static str> {
    dates::problem(opened_on).or_else(|| {
        let too_early = bottle.purchase_date.is_some_and(|bought| opened_on < bought);
        too_early.then_some("The opened date can't be before the purchase date.")
    })
}

fn finishing_problem(bottle: &Bottle, finished_on: Date) -> Option<&'static str> {
    dates::problem(finished_on).or_else(|| {
        if bottle.opened_on.is_some_and(|opened| finished_on < opened) {
            Some("The finished date can't be before the opened date.")
        } else if bottle.purchase_date.is_some_and(|bought| finished_on < bought) {
            Some("The finished date can't be before the purchase date.")
        } else {
            None
        }
    })
}

/// The rules for a bottle's dates all at once, with a message for every field that breaks one.
fn check_dates(bottle: &Bottle) -> laravel::Result<()> {
    let bought = bottle.purchase_date.and_then(dates::problem);
    let opened = match bottle.opened_on {
        Some(opened_on) => opening_problem(bottle, opened_on),
        None => (bottle.status == BottleStatus::Open).then_some("Enter the day you opened it."),
    };
    let finished = match bottle.finished_on {
        Some(finished_on) => finishing_problem(bottle, finished_on),
        None => (bottle.status == BottleStatus::Finished).then_some("Enter the day you finished it."),
    };

    let mut problems = InvalidInput::new();
    for (field, problem) in [
        ("purchase_date", bought),
        ("opened_on", opened),
        ("finished_on", finished),
    ] {
        if let Some(problem) = problem {
            problems.add(field, problem);
        }
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.into())
    }
}

fn is_same(bottle: &Bottle, other: &Bottle) -> bool {
    let fields = |bottle: &Bottle| {
        let dates = (bottle.purchase_date, bottle.opened_on, bottle.finished_on);
        (
            bottle.release_id,
            bottle.price.clone(),
            bottle.own_value.clone(),
            bottle.store.clone(),
            bottle.size_ml,
            bottle.stopper_letter,
            dates,
        )
    };
    fields(bottle) == fields(other)
}

fn invalid(field: &str, problem: &str) -> laravel::Error {
    InvalidInput::new().with(field, problem).into()
}

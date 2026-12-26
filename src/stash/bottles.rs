//! Adding bottles, and moving one between Sealed, Open and Finished (`docs/product/decisions.md` I).
//!
//! A date that can't be right fails with a message for its field: `purchase_date`, `opened_on` or `finished_on`.

use laravel::db;
use laravel::model::{create, update};
use laravel::time::civil::Date;
use laravel::validation::{InvalidInput, Validate};

use crate::models::{Bottle, BottleStatus, Release, ShelfState, User};
use crate::stash::{NewBottles, dates, lock, shelf};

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

/// Adds sealed bottles, which makes the bourbon Owned. `None` if it was merged into another one.
pub async fn add(user: &User, product_id: u64, new: &NewBottles) -> laravel::Result<Option<Added>> {
    new.validate().await?;
    if let Some(problem) = new.purchase_date.and_then(dates::problem) {
        return Err(invalid("purchase_date", problem));
    }

    db::transaction(async |_| {
        let Some(product) = lock::bourbon(user, product_id).await? else {
            return Ok(None);
        };
        if let Some(release_id) = new.release_id {
            let own = product.releases().filter(Release::id.eq(release_id));
            if !own.exists().await? {
                return Err(invalid("release_id", "Choose a release from the list, or none."));
            }
        }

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
            })
            .await?;
            bottles.push(bottle);
        }
        shelf::settle(user, product_id).await?;
        Ok(Some(Added { bottles, state_before }))
    })
    .await
}

/// Opens a sealed bottle. `None` if it isn't sealed any more.
pub async fn open(user: &User, bottle_id: u64, opened_on: Date) -> laravel::Result<Option<Bottle>> {
    db::transaction(async |_| {
        let mut bottle = lock::bottle(user, bottle_id).await?;
        if bottle.status != BottleStatus::Sealed {
            return Ok(None);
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
/// back if it's another one now, or was finished already.
pub async fn finish(
    user: &User,
    bottle_id: u64,
    shown: BottleStatus,
    finished_on: Date,
) -> laravel::Result<Option<Finished>> {
    db::transaction(async |_| {
        let mut bottle = lock::bottle(user, bottle_id).await?;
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

fn invalid(field: &str, problem: &str) -> laravel::Error {
    InvalidInput::new().with(field, problem).into()
}

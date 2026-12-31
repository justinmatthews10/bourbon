//! The state of a shelf entry. Any sealed or open bottle makes a bourbon Owned. Without one, it's Tasted if it was
//! Owned, and otherwise whatever the person chose.

use laravel::db::{self, Builder, values};
use laravel::model::{create, update};

use crate::models::{Bottle, ShelfEntry, ShelfState, StateBefore, Tasting, User};
use crate::stash::lock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chosen {
    Done,
    /// A sealed or open bottle keeps it Owned.
    HasBottles,
    /// The shelf, or the bourbon itself, isn't how the page showed it.
    Changed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TakenOff {
    Gone,
    /// It was on the wishlist, and has bottles or tastings to keep.
    NowTasted,
    /// Bottles or tastings have to be removed one by one first.
    HasHistory,
    /// The shelf, or the bourbon itself, isn't how the page showed it.
    Changed,
}

/// `shown` is the state the page showed, `None` for a bourbon that wasn't on the shelf.
pub async fn put_on_wishlist(user: &User, product_id: u64, shown: Option<ShelfState>) -> laravel::Result<Chosen> {
    choose(user, product_id, shown, ShelfState::Wishlist).await
}

/// `shown` is the state the page showed, `None` for a bourbon that wasn't on the shelf.
pub async fn mark_tasted(user: &User, product_id: u64, shown: Option<ShelfState>) -> laravel::Result<Chosen> {
    choose(user, product_id, shown, ShelfState::Tasted).await
}

async fn choose(
    user: &User,
    product_id: u64,
    shown: Option<ShelfState>,
    chosen: ShelfState,
) -> laravel::Result<Chosen> {
    db::transaction(async |_| {
        if lock::bourbon(user, product_id).await?.is_none() {
            return Ok(Chosen::Changed);
        }

        let entry = entry(user, product_id).await?;
        let state = entry.as_ref().map(|entry| entry.state);
        match entry {
            Some(entry) if entry.state == ShelfState::Owned => Ok(if shown == state {
                Chosen::HasBottles
            } else {
                Chosen::Changed
            }),
            // Also for a second tap, whose page still shows how it was before the first.
            Some(entry) if entry.state == chosen => Ok(Chosen::Done),
            _ if shown != state => Ok(Chosen::Changed),
            Some(mut entry) => {
                update!(entry {
                    state: chosen,
                    state_before_bottles: None
                })
                .await?;
                Ok(Chosen::Done)
            }
            None => {
                create!(ShelfEntry {
                    user: user,
                    product_id: product_id,
                    state: chosen
                })
                .await?;
                Ok(Chosen::Done)
            }
        }
    })
    .await
}

/// The person's entry for this bourbon, if it's on their shelf.
pub async fn entry(user: &User, product_id: u64) -> laravel::Result<Option<ShelfEntry>> {
    let entries = user.shelf_entries().filter(ShelfEntry::product_id.eq(product_id));
    entries.first().await
}

/// Takes a bourbon off the shelf or the wishlist. `shown` is the state the page showed.
pub async fn take_off(user: &User, product_id: u64, shown: ShelfState) -> laravel::Result<TakenOff> {
    db::transaction(async |_| {
        if lock::bourbon(user, product_id).await?.is_none() {
            return Ok(TakenOff::Changed);
        }
        // Also for a second tap, whose page still shows how it was before the first.
        let Some(mut entry) = entry(user, product_id).await? else {
            return Ok(TakenOff::Gone);
        };

        let has_history = has_history(user, product_id).await?;
        match (shown, entry.state) {
            (ShelfState::Wishlist, ShelfState::Tasted) if has_history => Ok(TakenOff::NowTasted),
            (shown, now) if shown != now => Ok(TakenOff::Changed),
            (ShelfState::Wishlist, _) if has_history => {
                update!(entry {
                    state: ShelfState::Tasted
                })
                .await?;
                Ok(TakenOff::NowTasted)
            }
            _ if has_history => Ok(TakenOff::HasHistory),
            _ => {
                entry.delete().await?;
                Ok(TakenOff::Gone)
            }
        }
    })
    .await
}

/// Call it after adding or changing a bottle or tasting, or removing a tasting, in the same transaction, after
/// `lock::bourbon`. A bourbon that wasn't on the shelf is now. Its state follows the bottles, and is Tasted without any.
pub async fn settle(user: &User, product_id: u64) -> laravel::Result<ShelfEntry> {
    let mut entry = match entry(user, product_id).await? {
        Some(entry) => entry,
        None => {
            let from_bottles = has_bottles(user, product_id).await?;
            create!(ShelfEntry {
                user: user,
                product_id: product_id,
                state: ShelfState::Tasted,
                state_before_bottles: from_bottles.then_some(StateBefore::OffShelf),
            })
            .await?
        }
    };
    follow_bottles(ShelfEntry::query().filter(ShelfEntry::id.eq(entry.id))).await?;
    entry.refresh().await?;
    Ok(entry)
}

/// `settle` for after removing a bottle, which isn't the same as finishing it: without any bottle left, the bourbon goes
/// back to how it was before. A rating makes it Tasted if it wasn't on the shelf, but doesn't end a search. Returns the state it has now, `None` if it's off the shelf.
pub(super) async fn settle_removal(user: &User, product_id: u64) -> laravel::Result<Option<ShelfState>> {
    let mut entry = settle(user, product_id).await?;
    let Some(before) = entry.state_before_bottles else {
        return Ok(Some(entry.state));
    };
    if has_bottles(user, product_id).await? {
        return Ok(Some(entry.state));
    }

    let state = match before {
        StateBefore::Wishlist => ShelfState::Wishlist,
        StateBefore::Tasted => ShelfState::Tasted,
        StateBefore::OffShelf if has_tastings(user, product_id).await? => ShelfState::Tasted,
        StateBefore::OffShelf => {
            entry.delete().await?;
            return Ok(None);
        }
    };
    update!(entry {
        state: state,
        state_before_bottles: None
    })
    .await?;
    Ok(Some(state))
}

/// Bottles, finished ones too, or tastings: what has to go first before the bourbon can leave the shelf.
pub async fn has_history(user: &User, product_id: u64) -> laravel::Result<bool> {
    Ok(has_bottles(user, product_id).await? || has_tastings(user, product_id).await?)
}

/// Which tab a Tasted bourbon is under on its owner's stash page. See `listing::Tab`.
pub async fn tab_without_bottles_left(user: &User, product_id: u64) -> laravel::Result<&'static str> {
    // It's Tasted, so any bottle there is, is finished.
    Ok(if has_bottles(user, product_id).await? {
        "Finished"
    } else {
        "Tasted"
    })
}

async fn has_bottles(user: &User, product_id: u64) -> laravel::Result<bool> {
    let bottles = user.bottles().filter(Bottle::product_id.eq(product_id));
    bottles.exists().await
}

async fn has_tastings(user: &User, product_id: u64) -> laravel::Result<bool> {
    let tastings = user.tastings().filter(Tasting::product_id.eq(product_id));
    tastings.exists().await
}

/// The one rule that ties states to bottles, for any number of entries.
pub(super) async fn follow_bottles(entries: Builder<ShelfEntry>) -> laravel::Result<()> {
    let has_unfinished = db::exists(
        Bottle::query()
            .filter(Bottle::user_id.eq(ShelfEntry::user_id) & Bottle::product_id.eq(ShelfEntry::product_id))
            .filter(Bottle::is_unfinished()),
    );
    let owned = ShelfEntry::state.eq(ShelfState::Owned);

    entries
        .clone()
        .filter(!owned.clone())
        .filter(has_unfinished.clone())
        .update_values(values! {
            "state_before_bottles": db::raw!("coalesce(state_before_bottles, state)"),
            state: ShelfState::Owned,
        })
        .await?;
    entries
        .filter(owned)
        .filter(!has_unfinished)
        .update_values(values! {
            // Only missing on an entry from before the app remembered it.
            "state_before_bottles": db::raw!("coalesce(state_before_bottles, 'off_shelf')"),
            state: ShelfState::Tasted,
        })
        .await?;
    Ok(())
}

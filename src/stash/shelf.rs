//! The state of a shelf entry. Any sealed or open bottle makes a bourbon Owned. Without one, it's Tasted if it was
//! Owned, and otherwise whatever the person chose.

use laravel::db::{self, Builder};
use laravel::model::{create, update};

use crate::models::{Bottle, ShelfEntry, ShelfState, User};
use crate::stash::lock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chosen {
    Done,
    /// A sealed or open bottle keeps it Owned.
    HasBottles,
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
                update!(entry { state: chosen }).await?;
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

/// Call it after adding, changing or deleting a bottle or tasting, in the same transaction, after `lock::bourbon`.
/// A bourbon that wasn't on the shelf is now. Its state follows the bottles, and is Tasted without any.
pub async fn settle(user: &User, product_id: u64) -> laravel::Result<ShelfEntry> {
    let mut entry = match entry(user, product_id).await? {
        Some(entry) => entry,
        None => {
            create!(ShelfEntry {
                user: user,
                product_id: product_id,
                state: ShelfState::Tasted
            })
            .await?
        }
    };
    follow_bottles(ShelfEntry::query().filter(ShelfEntry::id.eq(entry.id))).await?;
    entry.refresh().await?;
    Ok(entry)
}

/// The one rule that ties states to bottles, for any number of entries.
pub(super) async fn follow_bottles(entries: Builder<ShelfEntry>) -> laravel::Result<()> {
    let has_unfinished = db::exists(
        Bottle::query()
            .filter(Bottle::user_id.eq(ShelfEntry::user_id) & Bottle::product_id.eq(ShelfEntry::product_id))
            .filter(Bottle::is_unfinished()),
    );
    let owned = ShelfEntry::state.eq(ShelfState::Owned);

    update!(entries.clone().filter(!owned.clone()).filter(has_unfinished.clone()) { state: ShelfState::Owned }).await?;
    update!(entries.filter(owned).filter(!has_unfinished) { state: ShelfState::Tasted }).await?;
    Ok(())
}

//! How a friend's shelf and that of the person looking fit together. What "you want", "new to you" and "both own" mean is
//! written here and nowhere else, so a card, a chip and a list can't count differently.
//!
//! "Theirs" is always what friends see: approved whiskeys, and nothing while the stash is private. A whiskey of which
//! only finished bottles are left is Tasted on every shelf (`stash::shelf`), so it never counts as owned.

use std::collections::HashMap;

use laravel::db::{self, Condition};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use super::Friend;
use crate::models::{Product, ProductStatus, ShelfEntry, ShelfState, User};

/// A whiskey is in at most one of these.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Overlap {
    /// They own it, and it's on my wishlist.
    Want,
    /// They own or tasted it, and it isn't on my shelf at all.
    New,
    /// We both own it.
    Both,
}

impl Overlap {
    /// Inside a query about products.
    pub fn between(self, viewer: &User, friend: &Friend) -> Condition {
        let mine = viewer.id;
        // Nobody has id 0.
        let theirs = if friend.shares_stash() { friend.id() } else { 0 };
        let (theirs, mine) = match self {
            Self::Want => (
                on_shelf(theirs, &[ShelfState::Owned]),
                on_shelf(mine, &[ShelfState::Wishlist]),
            ),
            Self::New => (
                on_shelf(theirs, &[ShelfState::Owned, ShelfState::Tasted]),
                db::raw!("products.id not in (select product_id from shelf_entries where user_id = {mine})").into(),
            ),
            Self::Both => (
                on_shelf(theirs, &[ShelfState::Owned]),
                on_shelf(mine, &[ShelfState::Owned]),
            ),
        };
        Product::status.eq(ProductStatus::Approved) & theirs & mine
    }
}

fn on_shelf(owner_id: u64, states: &[ShelfState]) -> Condition {
    db::raw!(
        "products.id in (select product_id from shelf_entries where user_id = {owner_id} and state in ({...states}))"
    )
    .into()
}

/// How many whiskeys of a friend's visible shelf there are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub owned: i64,
    pub tasted: i64,
    pub want: i64,
    pub new: i64,
    pub both: i64,
}

#[derive(db::FromRow)]
struct CountsRow {
    user_id: u64,
    owned: i64,
    tasted: i64,
    want: i64,
    new: i64,
    both: i64,
}

/// By friend, in one query for all of them. Whoever keeps the stash private isn't in it. Everyone else is, also with
/// nothing on their shelf.
pub async fn counts(viewer: &User, friends: &[Friend]) -> laravel::Result<HashMap<u64, Counts>> {
    let sharing: Vec<u64> = friends
        .iter()
        .filter(|friend| friend.shares_stash())
        .map(Friend::id)
        .collect();
    if sharing.is_empty() {
        return Ok(HashMap::new());
    }
    let mut counts: HashMap<_, _> = sharing.iter().map(|id| (*id, Counts::default())).collect();
    let mine = viewer.id;
    let rows = db::query!(
        "select theirs.user_id,
            count(*) filter (where theirs.state = 'owned') as owned,
            count(*) filter (where theirs.state = 'tasted') as tasted,
            count(*) filter (where theirs.state = 'owned' and mine.state = 'wishlist') as want,
            count(*) filter (where mine.id is null) as new,
            count(*) filter (where theirs.state = 'owned' and mine.state = 'owned') as both
        from shelf_entries as theirs
        join products on products.id = theirs.product_id and products.status = 'approved'
        left join shelf_entries as mine on mine.user_id = {mine} and mine.product_id = theirs.product_id
        where theirs.user_id in ({...sharing}) and theirs.state in ('owned', 'tasted')
        group by theirs.user_id"
    )
    .select_as::<CountsRow>()
    .await?;
    for row in rows {
        let CountsRow {
            user_id,
            owned,
            tasted,
            want,
            new,
            both,
        } = row;
        let of_friend = Counts {
            owned,
            tasted,
            want,
            new,
            both,
        };
        counts.insert(user_id, of_friend);
    }
    Ok(counts)
}

/// On a drawn bottle of a friend's: what the person looking has to do with it. The page also says it in words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Mark {
    /// It's on my wishlist.
    Want,
    Own,
}

impl Mark {
    /// By the state on the shelf of the person looking. Only tasted has no mark.
    pub fn of(mine: ShelfState) -> Option<Self> {
        match mine {
            ShelfState::Wishlist => Some(Self::Want),
            ShelfState::Owned => Some(Self::Own),
            ShelfState::Tasted => None,
        }
    }
}

/// By whiskey id. One without a mark is left out.
pub async fn marks(viewer: &User, product_ids: &[u64]) -> laravel::Result<HashMap<u64, Mark>> {
    if product_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let entries = ShelfEntry::query()
        .filter(ShelfEntry::user_id.eq(viewer.id) & ShelfEntry::product_id.is_in(product_ids))
        .get()
        .await?;
    let marked = entries
        .into_iter()
        .filter_map(|entry| Some((entry.product_id, Mark::of(entry.state)?)));
    Ok(marked.collect())
}

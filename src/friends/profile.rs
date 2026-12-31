//! The top of every page about one friend: who it is, and what they share.

use serde::Serialize;

use super::Friend;
use super::blocks::Shown;
use crate::models::{ShelfState, User};
use crate::stash::listing::Shelf;

#[derive(Debug, Serialize)]
struct Shares {
    stash: bool,
    wishlist: bool,
}

#[derive(Debug, Serialize)]
struct Counts {
    owned: i64,
    tasted: i64,
}

#[derive(Debug, Serialize)]
pub struct Profile {
    friend: Friend,
    shares: Shares,
    /// `None` when they keep the stash private.
    counts: Option<Counts>,
    /// On their wishlist. `None` when they keep it private.
    wished: Option<i64>,
    /// For blocking them (`blocks::Shown`). `None` on the person's own preview, which has no menu.
    shown: Option<String>,
}

pub async fn profile(viewer: &User, friend: &Friend) -> laravel::Result<Profile> {
    let shown = if friend.id() == viewer.id {
        None
    } else {
        Some(Shown::seal(viewer, friend.id(), friend.name(), friend.username())?)
    };
    let totals = Shelf::of_friend(friend, viewer).totals().await?;
    let of = |state| {
        let found = totals.iter().find(|(counted, _)| *counted == state);
        found.map_or(0, |(_, count)| *count)
    };
    Ok(Profile {
        friend: friend.clone(),
        shares: Shares {
            stash: friend.shares_stash(),
            wishlist: friend.shares_wishlist(),
        },
        counts: friend.shares_stash().then(|| Counts {
            owned: of(ShelfState::Owned),
            tasted: of(ShelfState::Tasted),
        }),
        wished: friend.shares_wishlist().then(|| of(ShelfState::Wishlist)),
        shown,
    })
}

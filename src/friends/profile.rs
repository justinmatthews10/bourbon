//! The top of every page about one friend: who it is, and what they share.

use serde::Serialize;

use super::Friend;
use super::blocks::Shown;
use crate::models::User;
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
    Ok(Profile {
        friend: friend.clone(),
        shares: Shares {
            stash: friend.shares_stash(),
            wishlist: friend.shares_wishlist(),
        },
        counts: friend.shares_stash().then_some(Counts {
            owned: totals.owned,
            tasted: totals.tasted,
        }),
        wished: friend.shares_wishlist().then_some(totals.wishlist),
        shown,
    })
}

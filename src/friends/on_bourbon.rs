//! Which friends own, tasted or want one bourbon (story 8.6).

use std::collections::HashMap;

use laravel::db;
use laravel::numeric::Decimal;
use serde::Serialize;

use super::{Friend, friends};
use crate::models::{ShelfState, User};

#[derive(Debug, Serialize)]
pub struct Note {
    nose: Option<String>,
    palate: Option<String>,
    finish: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct FriendOnBourbon {
    friend: Friend,
    state: ShelfState,
    /// Their latest, "0.5" to "5".
    stars: Option<String>,
    /// What they wrote with that rating.
    note: Option<Note>,
}

/// What a friend has on their shelf, before their switches are followed.
#[derive(db::FromRow)]
struct Entry {
    user_id: u64,
    state: ShelfState,
    stars: Option<Decimal>,
    nose: Option<String>,
    palate: Option<String>,
    finish: Option<String>,
}

/// By name. Nobody for a bourbon that isn't approved.
pub async fn friends_on(user: &User, product_id: u64) -> laravel::Result<Vec<FriendOnBourbon>> {
    let friends = friends(user).await?;
    let mut entries = entries(&friends, product_id).await?;
    Ok(friends
        .into_iter()
        .filter_map(|friend| {
            let entry = entries.remove(&friend.id())?;
            shown(friend, entry)
        })
        .collect())
}

/// By person, with their latest rating.
async fn entries(friends: &[Friend], product_id: u64) -> laravel::Result<HashMap<u64, Entry>> {
    if friends.is_empty() {
        return Ok(HashMap::new());
    }
    let ids: Vec<_> = friends.iter().map(Friend::id).collect();
    let entries = db::query!(
        "select entries.user_id, entries.state, latest.stars, latest.nose, latest.palate, latest.finish
        from shelf_entries entries
        join products on products.id = entries.product_id and products.status = 'approved'
        left join lateral (
            select stars, nose, palate, finish from tastings
            where tastings.user_id = entries.user_id and tastings.product_id = entries.product_id
            -- As in `stash::tastings::latest_first`.
            order by tasted_on desc, id desc
            limit 1
        ) latest on true
        where entries.product_id = {product_id} and entries.user_id in ({...ids})"
    )
    .select_as::<Entry>()
    .await?;
    Ok(entries.into_iter().map(|entry| (entry.user_id, entry)).collect())
}

/// `None` if the friend keeps this to themselves.
fn shown(friend: Friend, entry: Entry) -> Option<FriendOnBourbon> {
    let shares_state = match entry.state {
        ShelfState::Owned | ShelfState::Tasted => friend.shares_stash(),
        ShelfState::Wishlist => friend.shares_wishlist(),
    };
    if !shares_state {
        return None;
    }

    // Stars are part of the stash, also for something on the wishlist.
    let stars = entry.stars.filter(|_| friend.shares_stash());
    let has_words = entry.nose.is_some() || entry.palate.is_some() || entry.finish.is_some();
    let note = (friend.shares_notes() && has_words).then_some(Note {
        nose: entry.nose,
        palate: entry.palate,
        finish: entry.finish,
    });
    Some(FriendOnBourbon {
        friend,
        state: entry.state,
        stars: stars.map(|stars| stars.normalized().to_string()),
        note,
    })
}

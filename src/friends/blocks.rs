//! Ending it: removing a friend, and people someone doesn't want to be found or asked by (story 8.3).

use laravel::db;
use laravel::model::create;
use serde::Serialize;

use super::requests::between;
use super::{friend, lock};
use crate::models::{Block, FriendshipState, User};

/// Ends a friendship on both sides, and returns the name of the former friend. A 404 for anyone who isn't one.
pub async fn unfriend(user: &User, friend_id: u64) -> laravel::Result<String> {
    db::transaction_with_attempts(3, async |_| {
        lock::both(user, friend_id).await?;
        let name = friend(user, friend_id).await?.name().to_owned();
        if let Some(row) = between(user.id, friend_id).await? {
            row.delete().await?;
        }
        Ok(name)
    })
    .await
}

/// Blocks a friend, or someone who asked, and ends whatever was between the two. Returns their name.
///
/// A 404 for everyone else, also for someone who was asked and said no: that would tell.
pub async fn block(user: &User, person_id: u64) -> laravel::Result<String> {
    db::transaction_with_attempts(3, async |_| {
        lock::both(user, person_id).await?;
        let row = between(user.id, person_id).await?;
        let known = row.filter(|row| row.state == FriendshipState::Accepted || row.asked_by == person_id);
        let Some(row) = known else {
            return Err(laravel::abort(404));
        };
        row.delete().await?;
        let person = User::find_or_fail(person_id).await?;
        create!(Block {
            user_id: user.id,
            blocked_id: person_id,
            username: person.username,
        })
        .await?;
        Ok(person.name)
    })
    .await
}

/// Takes someone off the person's own list. It doesn't make them friends again.
pub async fn unblock(user: &User, id: u64) -> laravel::Result<()> {
    db::transaction_with_attempts(3, async |_| {
        let mine = || Block::query().filter(Block::user_id.eq(user.id));
        let blocked_id = mine().find_or_fail(id).await?.blocked_id;
        lock::both(user, blocked_id).await?;
        // Again, because another page can have done it while this waited.
        mine().find_or_fail(id).await?.delete().await
    })
    .await
}

/// Someone on the person's own list of blocked people.
#[derive(Debug, Serialize)]
pub struct Blocked {
    /// The block's, for undoing it. Not the person's.
    id: u64,
    /// As it was when they were blocked.
    username: Option<String>,
}

/// Newest first.
pub async fn blocked_by(user: &User) -> laravel::Result<Vec<Blocked>> {
    let blocks = Block::query()
        .filter(Block::user_id.eq(user.id))
        .order_by(Block::id.desc())
        .get()
        .await?;
    let blocked = blocks.into_iter().map(|block| Blocked {
        id: block.id,
        username: block.username,
    });
    Ok(blocked.collect())
}

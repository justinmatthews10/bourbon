//! Ending it: removing a friend, and people someone doesn't want to be found or asked by (story 8.3).

use laravel::model::{create, update};
use laravel::{crypt, db};
use serde::{Deserialize, Serialize};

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

/// Proof that a page showed someone as a friend or as someone who asked, and under which names. The page gets it sealed
/// and sends it back with a block. So a block counts when the other one ended it a moment earlier, and nobody can
/// block, and so look up, whoever has some id.
#[derive(Serialize, Deserialize)]
pub struct Shown {
    to: u64,
    person: u64,
    name: String,
    username: Option<String>,
}

impl Shown {
    pub fn seal(to: &User, person: u64, name: &str, username: Option<&str>) -> laravel::Result<String> {
        crypt::encrypt(Self {
            to: to.id,
            person,
            name: name.to_owned(),
            username: username.map(str::to_owned),
        })
    }

    /// `None` if we didn't make it, or made it for someone else or about someone else.
    fn open(sealed: &str, to: &User, person: u64) -> Option<Self> {
        let shown: Self = crypt::decrypt(sealed).ok()?;
        (shown.to == to.id && shown.person == person).then_some(shown)
    }
}

/// Blocks a friend, someone who asked, or someone who was `shown` as one of those, and ends whatever is between the
/// two. Returns their name.
///
/// A request of theirs counts as declined. If it went away, they could tell this from a request nobody answered.
///
/// A 404 for everyone else, also for someone who was asked and said no, because that would tell, and for someone whose
/// request was declined.
pub async fn block(user: &User, person_id: u64, shown: Option<&str>) -> laravel::Result<String> {
    let shown = shown.and_then(|sealed| Shown::open(sealed, user, person_id));
    db::transaction_with_attempts(3, async |_| {
        lock::both(user, person_id).await?;
        let person = User::find_or_fail(person_id).await?;
        let row = between(user.id, person_id).await?;
        // Not after a no, or an earlier block: that row stays, whatever they're called by now.
        let is_known = row.as_ref().is_some_and(|row| match row.state {
            FriendshipState::Accepted => true,
            FriendshipState::Waiting => row.asked_by == person_id,
            FriendshipState::Declined => false,
        });
        // Once it ended, they may go by other names, and those are no longer this person's to know.
        let (name, username) = match &shown {
            _ if is_known => (person.name, person.username),
            Some(shown) => (shown.name.clone(), shown.username.clone()),
            None => return Err(laravel::abort(404)),
        };
        match row {
            Some(mut row) if row.asked_by == person_id && row.state != FriendshipState::Accepted => {
                update!(row {
                    state: FriendshipState::Declined
                })
                .await?;
            }
            Some(row) => row.delete().await?,
            None => {}
        }
        // Can be there already, from another page.
        let there = Block::query().filter(Block::user_id.eq(user.id) & Block::blocked_id.eq(person_id));
        if !there.exists().await? {
            create!(Block {
                user_id: user.id,
                blocked_id: person_id,
                username: username,
            })
            .await?;
        }
        Ok(name)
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

//! Ending it: removing a friend, and people someone doesn't want to be found or asked by (story 8.3).

use laravel::model::create;
use laravel::{crypt, db};
use serde::{Deserialize, Serialize};

use super::requests::between;
use super::{Friend, friend, lock};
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
/// A 404 for everyone else, also for someone who was asked and said no: that would tell.
pub async fn block(user: &User, person_id: u64, shown: Option<&str>) -> laravel::Result<String> {
    let shown = shown.and_then(|sealed| Shown::open(sealed, user, person_id));
    db::transaction_with_attempts(3, async |_| {
        lock::both(user, person_id).await?;
        let person = User::find_or_fail(person_id).await?;
        let row = between(user.id, person_id).await?;
        let is_known = row
            .as_ref()
            .is_some_and(|row| row.state == FriendshipState::Accepted || row.asked_by == person_id);
        // Once it ended, they may go by other names, and those are no longer this person's to know.
        let (name, username) = match &shown {
            _ if is_known => (person.name, person.username),
            Some(shown) => (shown.name.clone(), shown.username.clone()),
            None => return Err(laravel::abort(404)),
        };
        if let Some(row) = row {
            row.delete().await?;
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

/// A line of the friend list, where a friend can be blocked.
#[derive(Serialize)]
pub struct Listed {
    #[serde(flatten)]
    friend: Friend,
    shown: String,
}

pub fn listed(user: &User, friends: &[Friend]) -> laravel::Result<Vec<Listed>> {
    let listed = friends.iter().map(|friend| {
        Ok(Listed {
            shown: Shown::seal(user, friend.id(), friend.name(), friend.username())?,
            friend: friend.clone(),
        })
    });
    listed.collect()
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

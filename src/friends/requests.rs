//! Finding someone by username, asking to be friends, and the answer (story 8.2).
//!
//! Someone who was declined isn't told. So whatever they do next, their answers and pages are the same as when nobody
//! has answered yet, down to the request's number.

use std::time::Duration;

use laravel::db::{self, Condition};
use laravel::model::{create, update};
use laravel::{cache, now};
use serde::Serialize;

use super::access::not_blocked;
use super::blocks::Shown;
use super::lock;
use crate::models::{Friendship, FriendshipState, User};

/// New requests by one person in any 24 hours.
pub const MOST_A_DAY: usize = 20;
const DAY: Duration = Duration::from_secs(24 * 60 * 60);
const SHORTEST_SEARCH: usize = 3;
const MOST_FOUND: u64 = 10;

/// How things stand with someone, as the person looking may know it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Standing {
    None,
    /// Also when the answer was no.
    Requested,
    AskedMe,
    Friends,
}

impl Standing {
    fn new(row: Option<&Friendship>, viewer_id: u64) -> Self {
        let Some(row) = row else { return Self::None };
        match (row.state, row.asked_by == viewer_id) {
            (FriendshipState::Accepted, _) => Self::Friends,
            (FriendshipState::Waiting, false) => Self::AskedMe,
            (FriendshipState::Declined, false) => Self::None,
            (_, true) if row.taken_back => Self::None,
            (_, true) => Self::Requested,
        }
    }
}

/// What search and share links show of someone. Never a name or their id.
#[derive(Debug, Serialize)]
pub struct Found {
    username: String,
    standing: Standing,
    /// The request's id, for taking it back or accepting it.
    request: Option<u64>,
}

impl Found {
    fn new(username: String, row: Option<&Friendship>, viewer_id: u64) -> Self {
        let standing = Standing::new(row, viewer_id);
        let has_request = matches!(standing, Standing::Requested | Standing::AskedMe);
        Self {
            username,
            standing,
            request: row.filter(|_| has_request).map(|row| row.id),
        }
    }
}

/// People whose username starts with this, from 3 letters on.
pub async fn search(viewer: &User, typed: &str) -> laravel::Result<Vec<Found>> {
    let Some(start) = as_username(typed).filter(|start| start.len() >= SHORTEST_SEARCH) else {
        return Ok(Vec::new());
    };
    let people = User::query()
        .filter(User::username.starts_with(start))
        .filter(User::id.ne(viewer.id))
        .filter(not_blocked(viewer))
        .order_by(db::raw!("lower(users.username)"))
        .limit(MOST_FOUND)
        .get()
        .await?;

    let ids: Vec<_> = people.iter().map(|person| person.id).collect();
    let with_me = Friendship::low_user_id.eq(viewer.id) & Friendship::high_user_id.is_in(ids.clone())
        | Friendship::high_user_id.eq(viewer.id) & Friendship::low_user_id.is_in(ids);
    let rows = Friendship::query().filter(with_me).get().await?;
    let found = people.into_iter().filter_map(|person| {
        let row = rows.iter().find(|row| row.other(viewer.id) == person.id);
        Some(Found::new(person.username?, row, viewer.id))
    });
    Ok(found.collect())
}

/// Who a share link is about. `None` for nobody, for the person themselves and when one of the two blocked the other.
pub async fn by_username(viewer: &User, typed: &str) -> laravel::Result<Option<Found>> {
    let Some(person) = findable(viewer, typed).await? else {
        return Ok(None);
    };
    let row = between(viewer.id, person.id).await?;
    Ok(person
        .username
        .map(|username| Found::new(username, row.as_ref(), viewer.id)))
}

async fn findable(viewer: &User, typed: &str) -> laravel::Result<Option<User>> {
    let Some(username) = as_username(typed) else {
        return Ok(None);
    };
    User::query()
        .filter(db::raw!("lower(users.username) = {username}"))
        .filter(User::id.ne(viewer.id))
        .filter(not_blocked(viewer))
        .first()
        .await
}

/// In lower case. `None` if no username can have these characters.
fn as_username(typed: &str) -> Option<String> {
    let typed = typed.trim();
    let allowed = |character: char| character.is_ascii_alphanumeric() || character == '_';
    typed.chars().all(allowed).then(|| typed.to_ascii_lowercase())
}

pub(super) async fn between(one: u64, other: u64) -> laravel::Result<Option<Friendship>> {
    let rows = Friendship::query().filter(Friendship::is_between(one, other));
    rows.first().await
}

/// What came of asking someone.
#[derive(Debug)]
pub enum Asked {
    /// Also when they had been asked before. Holds their username.
    Requested(String),
    /// They had asked already, or were a friend. Holds their name.
    Friends(String),
    /// Nobody can be found by that username, for whatever reason.
    Nobody,
    /// The person has none of their own, so the other one couldn't see who asks.
    NoUsername,
    TooMany(Duration),
}

pub async fn ask(user: &User, username: &str) -> laravel::Result<Asked> {
    db::transaction_with_attempts(3, async |_| {
        let Some(found) = findable(user, username).await? else {
            return Ok(Asked::Nobody);
        };
        let me = lock::both(user, found.id).await?;
        // Either of them can have changed something while this waited: a username, or a block.
        let still_there = findable(&me, username).await?.filter(|person| person.id == found.id);
        let Some(person) = still_there else {
            return Ok(Asked::Nobody);
        };
        if me.username.is_none() {
            return Ok(Asked::NoUsername);
        }

        let row = between(me.id, person.id).await?;
        match (Standing::new(row.as_ref(), me.id), row) {
            (Standing::Friends, _) => Ok(Asked::Friends(person.name)),
            // Both asked. Also after a no: anything else would tell the other one about it.
            (_, Some(mut row)) if row.asked_by == person.id && !row.taken_back => {
                update!(row {
                    state: FriendshipState::Accepted
                })
                .await?;
                Ok(Asked::Friends(person.name))
            }
            (Standing::Requested, Some(mut row)) => {
                // They typed this name, so they know it.
                update!(row {
                    asked_username: person.username.clone()
                })
                .await?;
                Ok(Asked::Requested(person.username.unwrap_or_default()))
            }
            (_, before) => {
                if let Some(wait) = count_new_request(&me).await? {
                    return Ok(Asked::TooMany(wait));
                }
                request(&me, &person, before).await?;
                Ok(Asked::Requested(person.username.unwrap_or_default()))
            }
        }
    })
    .await
}

/// How long to wait, if this one is too many. The person is locked by now, so no two requests count as one.
///
/// Not the framework's limiter: that hands one back every 72 minutes, so almost 40 would fit in a day.
async fn count_new_request(user: &User) -> laravel::Result<Option<Duration>> {
    let key = format!("friend-requests-a-day:{}", user.id);
    let now = now().timestamp().as_millisecond();
    let left_of_day =
        |asked_at: i64| DAY.saturating_sub(Duration::from_millis(now.saturating_sub(asked_at).unsigned_abs()));

    // When they asked, oldest first.
    let mut asked: Vec<i64> = cache::get(&key).await?.unwrap_or_default();
    asked.retain(|&at| !left_of_day(at).is_zero());
    if asked.len() >= MOST_A_DAY {
        return Ok(asked.first().map(|&oldest| left_of_day(oldest)));
    }
    asked.push(now);
    cache::put(&key, asked, DAY).await?;
    Ok(None)
}

/// Always a new row, because its number is in the page: one that comes back would tell that the last one was declined.
async fn request(me: &User, person: &User, before: Option<Friendship>) -> laravel::Result<()> {
    // Declined and taken back. They said no already, so they aren't shown it again.
    let state = if before.as_ref().is_some_and(|before| before.asked_by == me.id) {
        FriendshipState::Declined
    } else {
        FriendshipState::Waiting
    };
    if let Some(before) = before {
        before.delete().await?;
    }
    let (low, high) = Friendship::pair(me.id, person.id);
    create!(Friendship {
        low_user_id: low,
        high_user_id: high,
        asked_by: me.id,
        state: state,
        asked_username: person.username.clone(),
    })
    .await?;
    Ok(())
}

/// What came of answering a request, or of taking it back.
#[derive(Debug)]
pub enum Outcome {
    Done,
    /// It was accepted before this, from another page.
    AlreadyFriends,
}

/// Says yes, and returns the name of the new friend. A 404 unless this person was asked, and hasn't said no.
pub async fn accept(user: &User, id: u64) -> laravel::Result<(Outcome, String)> {
    db::transaction_with_attempts(3, async |_| {
        let mut row = asked_of(user, id).await?;
        let name = User::find_or_fail(row.asked_by).await?.name;
        if row.state == FriendshipState::Accepted {
            return Ok((Outcome::AlreadyFriends, name));
        }
        update!(row {
            state: FriendshipState::Accepted
        })
        .await?;
        Ok((Outcome::Done, name))
    })
    .await
}

/// Says no. The other one isn't told. A 404 as for `accept`.
pub async fn decline(user: &User, id: u64) -> laravel::Result<Outcome> {
    db::transaction_with_attempts(3, async |_| {
        let mut row = asked_of(user, id).await?;
        if row.state == FriendshipState::Accepted {
            return Ok(Outcome::AlreadyFriends);
        }
        update!(row {
            state: FriendshipState::Declined
        })
        .await?;
        Ok(Outcome::Done)
    })
    .await
}

/// A 404 unless this person asked, and it wasn't taken back yet.
pub async fn take_back(user: &User, id: u64) -> laravel::Result<Outcome> {
    db::transaction_with_attempts(3, async |_| {
        let mut row = locked(user, id).await?;
        if row.asked_by != user.id || row.taken_back {
            return Err(laravel::abort(404));
        }
        match row.state {
            FriendshipState::Accepted => return Ok(Outcome::AlreadyFriends),
            FriendshipState::Waiting => row.delete().await?,
            // Kept, so that asking again stays as quiet as the first time.
            FriendshipState::Declined => update!(row { taken_back: true }).await?,
        }
        Ok(Outcome::Done)
    })
    .await
}

/// A request to this person that waits or was accepted.
async fn asked_of(user: &User, id: u64) -> laravel::Result<Friendship> {
    let row = locked(user, id).await?;
    if row.asked_by == user.id || row.state == FriendshipState::Declined {
        return Err(laravel::abort(404));
    }
    Ok(row)
}

/// The person's own row, whoever asked, with both people locked. A 404 for anyone else's.
async fn locked(user: &User, id: u64) -> laravel::Result<Friendship> {
    let mine = || Friendship::query().filter(Friendship::involves(user.id));
    let row = mine().find_or_fail(id).await?;
    lock::both(user, row.other(user.id)).await?;
    // Again, because it can have been answered, taken back or blocked while this waited.
    mine().find_or_fail(id).await
}

/// Someone who asked the person and waits for an answer.
#[derive(Debug, Serialize)]
pub struct Waiting {
    /// The request's.
    id: u64,
    /// Whoever asked.
    person_id: u64,
    name: String,
    username: Option<String>,
    /// For blocking them (`Shown`).
    shown: String,
}

/// Newest first.
pub async fn waiting_for(user: &User) -> laravel::Result<Vec<Waiting>> {
    let rows = Friendship::query()
        .filter(waits_for(user))
        .order_by(Friendship::id.desc())
        .get()
        .await?;
    let ids: Vec<_> = rows.iter().map(|row| row.asked_by).collect();
    let people = User::query().filter(User::id.is_in(ids)).get().await?;
    let waiting = rows.into_iter().filter_map(|row| {
        let person = people.iter().find(|person| person.id == row.asked_by)?;
        let shown = Shown::seal(user, person.id, &person.name, person.username.as_deref());
        Some(shown.map(|shown| Waiting {
            id: row.id,
            person_id: person.id,
            name: person.name.clone(),
            username: person.username.clone(),
            shown,
        }))
    });
    waiting.collect()
}

/// Someone the person asked, who hasn't said yes. Says nothing that would tell whether they said no: no state, and no
/// time, because the row's own changes with an answer.
#[derive(Debug, Serialize)]
pub struct Sent {
    /// The request's, for taking it back.
    id: u64,
    /// As it was when they were asked. A new one would lead someone who was declined to them again.
    username: String,
}

/// Newest first, by when they were asked. An answer, a block or a new username changes nothing here. Requests from
/// before the username was kept aren't in it.
pub async fn sent_by(user: &User) -> laravel::Result<Vec<Sent>> {
    let rows = Friendship::query()
        .filter(Friendship::involves(user.id) & Friendship::asked_by.eq(user.id))
        .filter(Friendship::state.ne(FriendshipState::Accepted) & Friendship::taken_back.eq(false))
        .order_by(Friendship::id.desc())
        .get()
        .await?;
    let sent = rows.into_iter().filter_map(|row| {
        Some(Sent {
            id: row.id,
            username: row.asked_username?,
        })
    });
    Ok(sent.collect())
}

fn waits_for(user: &User) -> Condition {
    Friendship::involves(user.id) & Friendship::asked_by.ne(user.id) & Friendship::state.eq(FriendshipState::Waiting)
}

/// For the dot in the navigation, so it runs on every page.
pub async fn any_waiting(user: &User) -> laravel::Result<bool> {
    Friendship::query().filter(waits_for(user)).exists().await
}

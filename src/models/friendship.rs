use laravel::db::Condition;
use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum FriendshipState {
    /// One asked, and the other hasn't answered.
    Waiting,
    Accepted,
    /// The person who asked isn't told: to them it still looks like waiting.
    Declined,
}

/// Two people, once per pair, from the first request on. Never sent to a page: it tells who declined.
#[model]
pub struct Friendship {
    pub id: u64,
    /// The lower id of the two, whoever asked. See `Friendship::pair`.
    pub low_user_id: u64,
    pub high_user_id: u64,
    pub asked_by: u64,
    #[default]
    pub state: FriendshipState,
    /// Declined, and then taken back by the person who asked. They see "Add" again, the other one sees nothing.
    #[default]
    pub taken_back: bool,
    /// The username of the person who was asked, as it was then. Whoever asked may never learn a later one from this.
    pub asked_username: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub low_user: BelongsTo<User>,
    #[belongs_to]
    pub high_user: BelongsTo<User>,
}

impl Friendship {
    /// Two people in the order the table keeps them.
    pub fn pair(one: u64, other: u64) -> (u64, u64) {
        (one.min(other), one.max(other))
    }

    /// The one row there can be for these two.
    pub fn is_between(one: u64, other: u64) -> Condition {
        let (low, high) = Self::pair(one, other);
        Self::low_user_id.eq(low) & Self::high_user_id.eq(high)
    }

    /// The person's own rows, whoever asked.
    pub fn involves(person: u64) -> Condition {
        Self::low_user_id.eq(person) | Self::high_user_id.eq(person)
    }

    /// The one of the two who isn't `person`.
    pub fn other(&self, person: u64) -> u64 {
        if self.low_user_id == person {
            self.high_user_id
        } else {
            self.low_user_id
        }
    }
}

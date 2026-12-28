//! Which friends own, tasted or want one bourbon (story 8.6).

use serde::Serialize;

use super::Friend;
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

pub async fn friends_on(_user: &User, _product_id: u64) -> laravel::Result<Vec<FriendOnBourbon>> {
    Ok(Vec::new())
}

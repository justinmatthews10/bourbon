use laravel::prelude::*;
use serde::Serialize;

use crate::models::User;

/// The person's own username, and what their friends see.
#[derive(Serialize)]
pub struct Settings {
    username: Option<String>,
    shares_stash: bool,
    shares_wishlist: bool,
    shares_notes: bool,
}

pub fn of(user: &User) -> Settings {
    Settings {
        username: user.username.clone(),
        shares_stash: user.shares_stash,
        shares_wishlist: user.shares_wishlist,
        shares_notes: user.shares_notes,
    }
}

pub async fn update() -> laravel::Result<Redirect> {
    Err(laravel::abort(404))
}

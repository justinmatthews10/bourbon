use laravel::db;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::User;
use crate::rules::Username;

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

#[laravel::input]
#[validate(authenticated)]
pub struct Choices {
    /// Empty takes it away.
    #[validate(Username)]
    username: Option<String>,
    // A switch that isn't sent is off, so a mistake never shares more.
    #[serde(default)]
    shares_stash: bool,
    #[serde(default)]
    shares_wishlist: bool,
    #[serde(default)]
    shares_notes: bool,
}

/// Goes back to the page it was saved on: Friends, the profile, or someone's share link.
pub async fn update(user: Authenticated<User>, Valid(choices): Valid<Choices>) -> laravel::Result<Redirect> {
    let status = match choices.username {
        Some(_) => "Your username and what friends see are saved.",
        None => "Saved. Without a username, nobody can find you or ask you.",
    };

    let mut user = (*user).clone();
    let saved = update!(user {
        username: choices.username,
        shares_stash: choices.shares_stash,
        shares_wishlist: choices.shares_wishlist,
        shares_notes: choices.shares_notes,
    })
    .await;
    match saved {
        // The database decides, so two people who pick it at the same moment can't both have it.
        Err(error) if db::is_unique_violation(&error) => {
            invalid!(username => "That username is taken. Try another.")
        }
        saved => saved?,
    }

    Ok(Redirect::back().with("status", status))
}

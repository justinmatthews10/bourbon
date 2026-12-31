use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::friends::blocks;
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

/// Everything about what friends see, in one place.
pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    Ok(inertia::render(
        "Friends/Sharing",
        props! {
            settings => of(&user),
            blocked => blocks::blocked_by(&user).await?,
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Choices {
    /// Empty takes it away.
    #[validate(Username)]
    username: Option<String>,
    /// They didn't change it on this form. As with a switch that isn't sent, it stays as it is by now. So a form that was
    /// left open somewhere can't turn sharing on again, or bring back a username they removed.
    #[serde(default)]
    keep_username: bool,
    shares_stash: Option<bool>,
    shares_wishlist: Option<bool>,
    shares_notes: Option<bool>,
}

/// Goes back to the page it was saved on: Friends, What friends see, or someone's share link.
pub async fn update(user: Authenticated<User>, Valid(choices): Valid<Choices>) -> laravel::Result<Redirect> {
    let username = if choices.keep_username {
        user.username.clone()
    } else {
        choices.username
    };
    let status = match username {
        Some(_) if choices.keep_username => "What friends see is saved.",
        Some(_) => "Your username and what friends see are saved.",
        None => "Saved. Without a username, nobody can find you or ask you.",
    };

    let mut user = (*user).clone();
    let (stash, wishlist, notes) = (user.shares_stash, user.shares_wishlist, user.shares_notes);
    let saved = update!(user {
        username: username,
        shares_stash: choices.shares_stash.unwrap_or(stash),
        shares_wishlist: choices.shares_wishlist.unwrap_or(wishlist),
        shares_notes: choices.shares_notes.unwrap_or(notes),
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

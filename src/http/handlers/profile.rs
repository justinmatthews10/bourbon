use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use super::friend_settings;
use crate::api_tokens;
use crate::models::User;
use crate::rules::SingleLine;

#[laravel::input]
#[validate(authenticated)]
pub struct Profile {
    #[validate(bail, required.message("Enter your name."), max_length(255).message("Use 255 characters or fewer."), SingleLine)]
    name: String,
    /// The email the page showed. Only compared, never saved.
    shown_email: Option<String>,
}

/// Another tab, or a different choice at Google, can log in someone else than an open page shows.
/// Forms that change or delete an account send the email they showed, and stop here if it differs.
pub fn is_account_shown(user: &User, shown_email: Option<&str>) -> bool {
    shown_email == Some(user.email.as_str())
}

pub const OTHER_ACCOUNT: &str =
    "You're logged in to a different account now, so nothing was changed. Check that this is the right one.";

pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    let logs_in_with = json!({ "password": user.password.is_some(), "google": user.google_id.is_some() });

    let phone_logins = api_tokens::count(&user).await?;

    Ok(inertia::render(
        "Profile/Show",
        props! { logs_in_with, phone_logins, settings => friend_settings::of(&user) },
    ))
}

pub async fn update(user: Authenticated<User>, Valid(form): Valid<Profile>) -> laravel::Result<Redirect> {
    if !is_account_shown(&user, form.shown_email.as_deref()) {
        return Ok(redirect!(show).with("status", OTHER_ACCOUNT));
    }

    let mut user = (*user).clone();
    update!(user { name: form.name }).await?;

    Ok(redirect!(show).with("status", "Your name is saved."))
}

use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;
use crate::rules::SingleLine;

#[laravel::input]
#[validate(authenticated)]
pub struct Profile {
    #[validate(bail, required.message("Enter your name."), max_length(255), SingleLine)]
    name: String,
}

pub async fn show(user: Authenticated<User>) -> Page {
    let logs_in_with = json!({ "password": user.password.is_some(), "google": user.google_id.is_some() });

    inertia::render("Profile/Show", props! { logs_in_with })
}

pub async fn update(user: Authenticated<User>, Valid(form): Valid<Profile>) -> laravel::Result<Redirect> {
    let mut user = (*user).clone();
    update!(user { name: form.name }).await?;

    Ok(redirect!(show).with("status", "Your name is saved."))
}

use laravel::auth::Auth;
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;

use super::shelf;
use crate::models::User;
use crate::rules::{DateOfBirth, NotBreached};

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(bail, required, email, max_length(255), unique(User::email).message("That email is already registered. Log in instead."))]
    email: String,
    #[validate(bail, required, DateOfBirth)]
    date_of_birth: Date,
    #[validate(bail, required, password, NotBreached)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

pub async fn create() -> Page {
    inertia::render("auth/Register", props! {})
}

pub async fn store(auth: Auth<User>, Valid(form): Valid<Register>) -> laravel::Result<Redirect> {
    let created = create!(User {
        name: &form.name,
        email: &form.email,
        date_of_birth: form.date_of_birth,
        password: &form.password,
    })
    .await;

    let user = match created {
        // Two sign-ups with one email at the same moment both pass the `unique` rule.
        Err(error) if db::is_unique_violation(&error) => {
            invalid!(email => "That email is already registered. Log in instead.")
        }
        created => created?,
    };

    auth.login(&user).remember(form.remember).await?;

    Ok(redirect!(shelf::index))
}

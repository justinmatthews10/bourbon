use laravel::auth::Auth;
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;

use super::{google_login, shelf};
use crate::models::User;
use crate::rules::{DateOfBirth, NotBreached, SingleLine};

pub const EMAIL_TAKEN: &str = "That email is already registered. Log in instead.";

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(bail, required.message("Enter your name."), max_length(255).message("Use 255 characters or fewer."), SingleLine)]
    name: String,
    #[transform(lowercase)]
    #[validate(
        bail,
        required.message("Enter your email."),
        email.message("Enter a full email address, like sam@example.com."),
        max_length(255)
    )]
    email: String,
    #[validate(bail, required.message("Enter your date of birth."), DateOfBirth)]
    date_of_birth: Date,
    #[validate(bail, required.message("Enter a password."), password, NotBreached)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

pub async fn create() -> Page {
    inertia::render(
        "auth/Register",
        props! { google_login => google_login::is_configured() },
    )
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
        // The database decides, so two sign-ups at the same moment can't both win.
        Err(error) if db::is_unique_violation(&error) => {
            invalid!(email => EMAIL_TAKEN)
        }
        created => created?,
    };

    auth.login(&user).remember(form.remember).await?;

    Ok(Redirect::intended(shelf::index, ()))
}

use laravel::auth::Auth;
use laravel::db;
use laravel::inertia::{self, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::account_deletion;
use super::google_login::back_to_login;
use super::registration::{self, EMAIL_TAKEN};
use super::shelf;
use crate::models::User;
use crate::rules::DateOfBirth;

const SESSION_KEY: &str = "google_sign_up";

/// What Google told us about someone new. It waits in the session, not in `users`, so nobody has an
/// account before giving their date of birth.
#[derive(Serialize, Deserialize)]
pub struct PendingSignUp {
    google_id: String,
    name: String,
    email: String,
    expires_at: Timestamp,
}

impl PendingSignUp {
    pub fn new(google_id: String, name: Option<String>, email: String) -> Self {
        let name: String = name
            .unwrap_or_default()
            .chars()
            .filter(|character| !character.is_control())
            .take(255)
            .collect();

        Self {
            google_id,
            name: if name.trim().is_empty() { email.clone() } else { name },
            email,
            expires_at: (laravel::now() + 30.minutes()).into(),
        }
    }

    pub fn keep(&self, session: &Session) {
        session.put(SESSION_KEY, self);
    }

    fn find(session: &Session) -> Option<Self> {
        session
            .get::<Self>(SESSION_KEY)
            .filter(|pending| pending.expires_at > laravel::now().into())
    }
}

#[laravel::input]
#[validate(anyone)]
pub struct GoogleRegister {
    #[validate(bail, required.message("Enter your date of birth."), DateOfBirth)]
    date_of_birth: Date,
}

pub async fn create(session: Session) -> laravel::Result<Response> {
    let Some(pending) = PendingSignUp::find(&session) else {
        return Ok(redirect!(registration::create).into_response());
    };

    Ok(inertia::render(
        "auth/GoogleRegister",
        props! { account => json!({ "name": pending.name, "email": pending.email }) },
    )
    .into_response())
}

pub async fn store(
    auth: Auth<User>,
    session: Session,
    Valid(form): Valid<GoogleRegister>,
) -> laravel::Result<Redirect> {
    let Some(pending) = PendingSignUp::find(&session) else {
        return Ok(redirect!(registration::create).with("status", "That Google login expired. Try again."));
    };

    let created = create!(User {
        name: &pending.name,
        email: &pending.email,
        email_verified_at: laravel::now(),
        date_of_birth: form.date_of_birth,
        google_id: &pending.google_id,
    })
    .await;
    session.forget(SESSION_KEY);

    let user = match created {
        Err(error) if db::is_unique_violation(&error) => return Ok(back_to_login(EMAIL_TAKEN)),
        created => created?,
    };

    auth.login(&user).await?;
    account_deletion::record_google_login(&session);

    Ok(redirect!(shelf::index))
}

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
use super::google_login::{GOOGLE_LOGIN_EXPIRED, back_to_login};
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

    /// The waiting sign-up, or where to go when there is none.
    fn find(session: &Session) -> Result<Self, Redirect> {
        let Some(pending) = session.get::<Self>(SESSION_KEY) else {
            return Err(redirect!(registration::create));
        };
        if pending.expires_at > laravel::now().into() {
            return Ok(pending);
        }

        session.forget(SESSION_KEY);
        Err(redirect!(registration::create).with("status", GOOGLE_LOGIN_EXPIRED))
    }
}

#[laravel::input]
#[validate(anyone)]
pub struct GoogleRegister {
    #[validate(bail, required.message("Enter your date of birth."), DateOfBirth)]
    date_of_birth: Date,
    /// The email the page showed. Only compared, never saved.
    shown_email: Option<String>,
}

pub async fn create(session: Session) -> laravel::Result<Response> {
    let pending = match PendingSignUp::find(&session) {
        Ok(pending) => pending,
        Err(elsewhere) => return Ok(elsewhere.into_response()),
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
    let pending = match PendingSignUp::find(&session) {
        Ok(pending) => pending,
        Err(elsewhere) => return Ok(elsewhere),
    };

    // Another tab, or Back after switching Google accounts, can show someone else than the one waiting.
    if form.shown_email.as_deref() != Some(pending.email.as_str()) {
        return Ok(redirect!(create).with(
            "status",
            "You switched Google accounts. Check that this is the right one.",
        ));
    }

    let created = create!(User {
        name: &pending.name,
        email: &pending.email,
        email_verified_at: laravel::now(),
        date_of_birth: form.date_of_birth,
        google_id: &pending.google_id,
    })
    .await;

    let user = match created {
        Err(error) if db::is_unique_violation(&error) => {
            session.forget(SESSION_KEY);
            return Ok(back_to_login(EMAIL_TAKEN));
        }
        created => created?,
    };

    session.forget(SESSION_KEY);
    auth.login(&user).await?;
    account_deletion::record_google_login(&session);

    Ok(Redirect::intended(shelf::index, ()))
}

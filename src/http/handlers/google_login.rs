use laravel::auth::Auth;
use laravel::auth::social::{self, Provider};
use laravel::model::update;
use laravel::prelude::*;

use super::google_registration::{self, PendingSignUp};
use super::{account_deletion, session, shelf};
use crate::models::User;

pub fn is_configured() -> bool {
    laravel::config().social.client("google").is_some()
}

/// Sends the visitor to Google, which always asks which account to use.
pub async fn create() -> laravel::Result<Redirect> {
    social::provider(Provider::GOOGLE)
        .with([("prompt", "select_account")])
        .redirect()
}

/// Google sends the visitor back here.
pub async fn store(auth: Auth<User>, session: Session) -> laravel::Result<Redirect> {
    let profile = match social::user(Provider::GOOGLE).await {
        Ok(profile) => profile,
        Err(social::Error::Denied) => return Ok(back_to_login("Google login was cancelled.")),
        Err(social::Error::InvalidState) => return Ok(back_to_login("That Google login expired. Try again.")),
        Err(error @ social::Error::Provider(_)) => {
            laravel::report(error);
            return Ok(back_to_login(
                "Google login isn't working right now. Try again in a minute.",
            ));
        }
        Err(error) => return Err(error.into()),
    };

    if let Some(user) = User::first_where(User::google_id.eq(&profile.id)).await? {
        return log_in(&auth, &session, &user).await;
    }

    // Google must vouch for the email, or anyone could claim someone else's account.
    let Some(email) = profile.verified_email().map(str::to_lowercase) else {
        return Ok(back_to_login(
            "Google hasn't confirmed your email address, so we can't use it.",
        ));
    };

    let Some(mut user) = User::first_where(User::email.eq(&email)).await? else {
        PendingSignUp::new(profile.id, profile.name, email).keep(&session);
        return Ok(redirect!(google_registration::create));
    };

    if user.google_id.is_some() {
        return Ok(back_to_login(
            "That email belongs to an account with a different Google login.",
        ));
    }

    if user.email_verified_at.is_none() {
        // Whoever chose this password never proved the email is theirs. Clearing it also logs them out.
        update!(user {
            google_id: profile.id,
            password: None,
            email_verified_at: laravel::now()
        })
        .await?;
    } else {
        update!(user { google_id: profile.id }).await?;
    }

    log_in(&auth, &session, &user).await
}

async fn log_in(auth: &Auth<User>, session: &Session, user: &User) -> laravel::Result<Redirect> {
    auth.login(user).await?;
    account_deletion::record_google_login(session);

    Ok(Redirect::intended(shelf::index, ()))
}

pub fn back_to_login(status: &str) -> Redirect {
    redirect!(session::create).with("status", status)
}

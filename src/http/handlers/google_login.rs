use laravel::auth::Auth;
use laravel::auth::social::{self, Provider};
use laravel::prelude::*;

use super::google_registration::{self, PendingSignUp};
use super::{account_deletion, session, shelf};
use crate::models::User;

pub const GOOGLE_LOGIN_EXPIRED: &str = "That Google login expired. Try again.";

pub fn is_configured() -> bool {
    laravel::config().social.client("google").is_some()
}

/// Sends the visitor to Google, which always asks which account to use.
pub async fn create() -> laravel::Result<Redirect> {
    social::provider(Provider::GOOGLE)
        .with([("prompt", "select_account")])
        .redirect()
}

#[laravel::query]
pub struct Callback {
    error: Option<String>,
}

/// Google sends the visitor back here.
pub async fn store(auth: Auth<User>, session: Session, Query(callback): Query<Callback>) -> laravel::Result<Redirect> {
    let profile = match social::user(Provider::GOOGLE).await {
        Ok(profile) => profile,
        Err(social::Error::Denied) => return Ok(back_to_login("Google login was cancelled.")),
        Err(social::Error::InvalidState) => return Ok(back_to_login(GOOGLE_LOGIN_EXPIRED)),
        Err(error @ social::Error::Provider(_)) => {
            // Anyone can open this page with a made-up error, so only our own failures are reported.
            if callback.error.is_none() {
                laravel::report(error);
            }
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
            "Google hasn't confirmed your email address yet. Confirm it with Google, or use an email and password.",
        ));
    };

    let Some(mut user) = User::first_where(User::email.eq(&email)).await? else {
        PendingSignUp::new(profile.id, profile.name, email).keep(&session);
        return Ok(redirect!(google_registration::create));
    };

    if user.google_id.is_some() {
        return Ok(back_to_login(
            "That email belongs to an account with a different Google login. Choose the one you used before.",
        ));
    }

    // Google can only be sure who owns an address today if it runs the email itself.
    if !email.ends_with("@gmail.com") && !profile.raw["hd"].is_string() {
        return Ok(back_to_login(
            "You already have an account with that email. Log in with your password.",
        ));
    }

    let password_removed = user.link_google(profile.id).await?;
    let to_shelf = log_in(&auth, &session, &user).await?;
    if password_removed {
        return Ok(to_shelf.with(
            "status",
            "You now log in with Google. We removed the old password, because we never checked who set it.",
        ));
    }

    Ok(to_shelf)
}

async fn log_in(auth: &Auth<User>, session: &Session, user: &User) -> laravel::Result<Redirect> {
    auth.login(user).await?;
    account_deletion::record_google_login(session);

    Ok(Redirect::intended(shelf::index, ()))
}

pub fn back_to_login(status: &str) -> Redirect {
    redirect!(session::create).with("status", status)
}

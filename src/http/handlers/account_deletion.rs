use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::Serialize;

use super::{profile, session};
use crate::actions::accounts;
use crate::http::wait;
use crate::models::User;

const GOOGLE_LOGIN_AT: &str = "google_login_at";

/// How someone shows the account is theirs before it's deleted.
#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum Proof {
    Password,
    RecentGoogleLogin,
    OldGoogleLogin,
}

impl Proof {
    fn of(user: &User, session: &Session) -> Self {
        if user.password.is_some() {
            return Self::Password;
        }

        let oldest: Timestamp = (laravel::now() - 10.minutes()).into();
        match session.get::<Timestamp>(GOOGLE_LOGIN_AT) {
            Some(logged_in_at) if logged_in_at >= oldest => Self::RecentGoogleLogin,
            _ => Self::OldGoogleLogin,
        }
    }
}

pub fn record_google_login(session: &Session) {
    session.put(GOOGLE_LOGIN_AT, Timestamp::from(laravel::now()));
}

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteAccount {
    /// Empty for people who only log in with Google.
    password: Option<Password>,
    /// The email the page showed. Only compared, never saved.
    shown_email: Option<String>,
}

pub async fn create(user: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let only_admin = accounts::is_kept_as_only_admin(&user).await?;

    Ok(inertia::render(
        "Profile/Delete",
        props! { proof => Proof::of(&user, &session), only_admin },
    ))
}

pub async fn store(
    auth: Auth<User>,
    user: Authenticated<User>,
    session: Session,
    inertia: Inertia,
    Valid(form): Valid<DeleteAccount>,
) -> laravel::Result<Redirect> {
    if !profile::is_account_shown(&user, form.shown_email.as_deref()) {
        return Ok(redirect!(create).with("status", profile::OTHER_ACCOUNT));
    }

    match Proof::of(&user, &session) {
        Proof::Password => check_password(&auth, &user, form.password).await?,
        Proof::RecentGoogleLogin => {}
        // The page explains what to do.
        Proof::OldGoogleLogin => return Ok(redirect!(create)),
    }

    if !accounts::delete((*user).clone()).await? {
        return Ok(redirect!(create).with(
            "status",
            "You're the only admin, so your account can't be deleted yet. Make someone else an admin first.",
        ));
    }
    auth.logout_current_device().await?;
    inertia.clear_history();

    Ok(redirect!(session::create).with("status", "Your account is deleted."))
}

async fn check_password(auth: &Auth<User>, user: &User, password: Option<Password>) -> laravel::Result<()> {
    let Some(password) = password else {
        invalid!(password => "Enter your password.");
    };

    // Per account, so someone on a borrowed phone can't keep guessing. One more try every 3 minutes.
    let tries = format!("delete-account:{}", user.id);
    if let Err(blocked) = rate_limit::attempt(&tries, Limit::per(5, 15.minutes())).await? {
        let wait = wait::in_words(*blocked.retry_after());
        invalid!(password => format!("Too many tries. Try again in {wait}."));
    }

    if !auth.check_password(&password).await? {
        invalid!(password => "That's not your password.");
    }
    Ok(())
}

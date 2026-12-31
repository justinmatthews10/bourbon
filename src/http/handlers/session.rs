use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use super::{google_login, shelf};
use crate::http::{visitor, wait};
use crate::models::User;

pub const NO_MATCH: &str = "That email and password don't match an account.";

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(
        bail,
        required.message("Enter your email."),
        email.message("Enter a full email address, like sam@example.com.")
    )]
    email: String,
    #[validate(required.message("Enter your password."))]
    password: Password,
    #[serde(default)]
    remember: bool,
}

/// People land here when their session has ended without a logout in this tab: it expired, or another
/// tab ended it. Clearing the history keeps Back from showing the pages they saw while logged in.
#[laravel::auth::page(login)]
pub async fn create() -> Page {
    inertia::render("auth/Login", props! { google_login => google_login::is_configured() }).clear_history()
}

pub async fn store(auth: Auth<User>, form: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let network = visitor::network(form.request());
    let user = prove(&auth, &form.email, &form.password, &network).await?;
    auth.login(&user).remember(form.remember).await?;

    Ok(Redirect::intended(shelf::index, ()))
}

/// Whose email and password these are. Every refusal reads the same whether or not the email has an account.
/// Every way to log in with a password goes through here, so they share the limits.
pub async fn prove(auth: &Auth<User>, email: &str, password: &Password, network: &str) -> laravel::Result<User> {
    // The first limit slows one visitor. The second caps guesses at one account from many addresses.
    // In this order, a visitor who is already blocked can't use up the account's tries.
    let visitor = visitor_key(email, network);
    let account = account_key(email);
    for (key, limit) in [(&visitor, Limit::per_minute(5)), (&account, Limit::per_hour(100))] {
        if let Err(blocked) = rate_limit::attempt(key, limit).await? {
            let wait = wait::in_words(*blocked.retry_after());
            invalid!(email => format!("Too many tries. Try again in {wait}."));
        }
    }

    let Some(user) = auth.validate(email, password).await? else {
        invalid!(email => NO_MATCH);
    };

    clear_login_limits(email, network).await?;
    Ok(user)
}

/// Guests may call this too: a session that ended in another tab still needs its history cleared.
pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    // Also cancels "Keep me logged in" everywhere, so a copied cookie stops working.
    auth.logout().await?;
    inertia.clear_history();

    Ok(Redirect::to("/"))
}

/// For someone who has just proved the account is theirs.
pub async fn clear_login_limits(email: &str, network: &str) -> laravel::Result<()> {
    rate_limit::clear(&visitor_key(email, network)).await?;
    rate_limit::clear(&account_key(email)).await?;
    Ok(())
}

fn visitor_key(email: &str, network: &str) -> String {
    format!("login:{email}|{network}")
}

fn account_key(email: &str) -> String {
    format!("login-account:{email}")
}

use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use super::{google_login, shelf};
use crate::models::User;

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

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    inertia::render("auth/Login", props! { google_login => google_login::is_configured() })
}

/// Every refusal reads the same whether or not the email has an account.
pub async fn store(auth: Auth<User>, form: ValidRequest<Login>) -> laravel::Result<Redirect> {
    // The first limit slows one visitor. The second caps guesses at one account from many addresses.
    // In this order, a visitor who is already blocked can't use up the account's tries.
    let visitor = format!("login:{}|{}", form.email, form.request().ip_network());
    let account = format!("login-account:{}", form.email);
    for (key, limit) in [(&visitor, Limit::per_minute(5)), (&account, Limit::per_hour(100))] {
        if let Err(blocked) = rate_limit::attempt(key, limit).await? {
            let seconds = blocked.retry_after().as_secs() + 1;
            invalid!(email => format!("Too many tries. Try again in {seconds} seconds."));
        }
    }

    let Some(user) = auth.validate(&form.email, &form.password).await? else {
        invalid!(email => "That email and password don't match an account.");
    };

    rate_limit::clear(&visitor).await?;
    rate_limit::clear(&account).await?;
    auth.login(&user).remember(form.remember).await?;

    Ok(Redirect::intended(shelf::index, ()))
}

/// Guests may call this too: a session that ended in another tab still needs its history cleared.
pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    // Also cancels "Keep me logged in" everywhere, so a copied cookie stops working.
    auth.logout().await?;
    inertia.clear_history();

    Ok(Redirect::to("/"))
}

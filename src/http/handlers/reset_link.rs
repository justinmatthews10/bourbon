use laravel::auth::Passwords;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::task;
use laravel::validation::invalid;

use crate::models::User;

const LINK_SENT: &str = "If that email has an account, we've sent it a link. It works for 1 hour. \
                         Check your spam folder if you don't see it.";

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPassword {
    #[transform(lowercase)]
    #[validate(
        bail,
        required.message("Enter your email."),
        email.message("Enter a full email address, like sam@example.com."),
        max_length(255)
    )]
    email: String,
}

pub async fn create() -> Page {
    inertia::render("auth/ForgotPassword", props! {})
}

/// Every answer reads the same whether or not the email has an account.
pub async fn store(passwords: Passwords<User>, Valid(form): Valid<ForgotPassword>) -> laravel::Result<Redirect> {
    // Counted for every email, with an account or not. It stops one inbox being flooded.
    let key = format!("reset-link:{}", form.email);
    if let Err(blocked) = rate_limit::attempt(&key, Limit::per_hour(5)).await? {
        let minutes = blocked.retry_after().as_secs().div_ceil(60).max(1);
        let wait = if minutes == 1 {
            "1 minute".to_owned()
        } else {
            format!("{minutes} minutes")
        };
        invalid!(email => format!("Too many tries for this email. Try again in {wait}."));
    }

    // Looking up the account and sending the email happen after the answer, so its timing reveals
    // nothing. This also holds in production, where the `sync` queue sends within the caller.
    task::background(async move { passwords.send_reset_link(&form.email).await })?;

    Ok(redirect!(create).with("status", LINK_SENT))
}

use laravel::auth::Passwords;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::task;
use laravel::time::ToSpan;
use laravel::validation::invalid;

use crate::config::reset_email::ResetEmail;
use crate::http::handlers::google_login;
use crate::http::wait;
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

/// The live site starts without email. Then a link would only end up in its log, and nobody should wait for one.
fn can_email() -> bool {
    let config = laravel::config();
    config.mail.default != "log" || !config.app.env.is_production()
}

pub async fn create() -> Page {
    inertia::render(
        "auth/ForgotPassword",
        props! { can_email => can_email(), google_login => google_login::is_configured() },
    )
}

/// Every answer reads the same whether or not the email has an account.
pub async fn store(passwords: Passwords<User>, Valid(form): Valid<ForgotPassword>) -> laravel::Result<Redirect> {
    if !can_email() {
        return Ok(redirect!(create));
    }
    // Counted for every email, with an account or not. It stops one inbox being flooded.
    let key = format!("reset-link:{}", form.email);
    if let Err(blocked) = rate_limit::attempt(&key, Limit::per_hour(5)).await? {
        let wait = wait::in_words(*blocked.retry_after());
        invalid!(email => format!("Too many tries for this email. Try again in {wait}."));
    }

    // Looking up the account and sending the email happen on their own, so the answer's timing reveals nothing. This also
    // holds in production, where the `sync` queue sends within the caller.
    task::background(async move { passwords.send_reset_link(&form.email).await })?;
    // The hosting stops the processor once nobody waits for an answer, and the email would leave minutes late. So everyone
    // waits this long, whether or not there is an email to send.
    task::sleep(
        laravel::config()
            .section::<ResetEmail>()
            .wait_ms
            .unwrap_or(0)
            .milliseconds(),
    )
    .await;

    Ok(redirect!(create).with("status", LINK_SENT))
}

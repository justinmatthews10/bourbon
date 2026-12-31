use laravel::auth::Passwords;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::ValidationError;
use serde_json::json;

use super::session;
use crate::http::visitor;
use crate::models::User;
use crate::rules::NotBreached;

/// A link works only with the email it was sent to.
#[laravel::query]
pub struct ResetLink {
    #[default]
    email: String,
}

/// The password rules match sign-up (`registration::Register`).
#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(bail, required.message("Enter a password."), password, NotBreached)]
    password: Password,
}

async fn link_works(passwords: &Passwords<User>, email: &str, token: &str) -> laravel::Result<bool> {
    // No account has a NUL character in its email, and Postgres refuses to look one up.
    if email.contains('\0') {
        return Ok(false);
    }
    Ok(passwords.validate(email, token).await?.is_some())
}

#[laravel::auth::page(reset_password)]
pub async fn create(
    passwords: Passwords<User>,
    Params(token): Params<String>,
    Query(ResetLink { email }): Query<ResetLink>,
) -> laravel::Result<Page> {
    let works = link_works(&passwords, &email, &token).await?;
    let link = works.then(|| json!({ "token": token, "email": email }));

    Ok(inertia::render("auth/ResetPassword", props! { link }))
}

pub async fn store(
    passwords: Passwords<User>,
    inertia: Inertia,
    session: Session,
    Params(token): Params<String>,
    Query(ResetLink { email }): Query<ResetLink>,
    request: Request,
) -> laravel::Result<Response> {
    // Named, not "back": this page sends no referrer, so "back" could be a page open in another tab.
    let link = redirect!(create, token = &token, email = &email);

    // Checked first, so a made-up link can't use us to look up passwords in the breach list.
    if !link_works(&passwords, &email, &token).await? {
        return Ok(link.into_response());
    }
    let form: ResetPassword = match request.validate().await {
        Ok(form) => form,
        Err(ValidationError::Invalid(errors)) => return Ok(link.with_errors(errors).into_response()),
        Err(ValidationError::Failed(error)) => return Err(error),
    };

    // Also ends every session and "Keep me logged in" of the account.
    let mut user = passwords.reset(&email, &token, &form.password).await?;
    if user.email_verified_at.is_none() {
        // The link went to this email, so whoever used it owns the email.
        update!(user {
            email_verified_at: laravel::now()
        })
        .await?;
    }
    session::clear_login_limits(&user.email, &visitor::network(&request)).await?;

    session.flash("status", "Your password is changed. Log in with the new one.");
    // A full page load: otherwise the login page would keep this page's no-referrer rule, and a
    // failed login would go "back" to the used link.
    Ok(inertia.location(route!(session::create)?).into_response())
}

use laravel::prelude::*;

use super::profile::{self, OTHER_ACCOUNT};
use crate::api_tokens;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct EndPhoneLogins {
    /// The email the page showed. Only compared, never saved.
    shown_email: Option<String>,
}

pub async fn destroy(user: Authenticated<User>, Valid(form): Valid<EndPhoneLogins>) -> laravel::Result<Redirect> {
    let status = if profile::is_account_shown(&user, form.shown_email.as_deref()) {
        api_tokens::end_all(&user).await?;
        "No phone is logged in any more."
    } else {
        OTHER_ACCOUNT
    };
    Ok(redirect!(profile::show).with("status", status))
}

use laravel::auth::Auth;
use laravel::inertia::Inertia;
use laravel::prelude::*;

use super::account_deletion;
use crate::models::User;

/// Logs out someone whose Google login is too old to delete their account. As a guest, the delete
/// page sends them to the login page and is where they land after it.
pub async fn store(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout_current_device().await?;
    inertia.clear_history();

    Ok(redirect!(account_deletion::create))
}

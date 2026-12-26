use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::http::handlers::shelf;
use crate::models::User;

/// Password resets are for logged-out visitors. Someone logged in, perhaps in another tab, is told
/// that nothing changed instead of landing on their stash without a word.
#[middleware]
pub async fn no_reset_while_logged_in(request: Request, next: Next) -> laravel::Result<Response> {
    let user: Option<User> = request.user().await?;
    if user.is_none() {
        return Ok(next.run(request).await);
    }

    Ok(redirect!(shelf::index)
        .with(
            "status",
            "You're logged in, so your password wasn't changed. To use a reset link, log out and open it again.",
        )
        .into_response())
}

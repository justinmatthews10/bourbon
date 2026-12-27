use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::http::handlers::profile::OTHER_ACCOUNT;
use crate::http::handlers::shelf;
use crate::models::User;

/// The id of the person whose page a change was made on. `lib/shown-person.ts` sends it with every request.
pub const SHOWN_PERSON: &str = "x-shown-person";

/// Someone else can log in from another tab while a page stays open. What's done on that page then isn't saved for
/// anyone: the new person lands on their own stash. Only compared, never used to choose the account.
#[middleware]
pub async fn only_the_person_shown(request: Request, next: Next) -> laravel::Result<Response> {
    let user: Option<User> = request.user().await?;
    let shown = request.header(SHOWN_PERSON).and_then(|id| id.parse().ok());

    if user.is_some_and(|user| shown == Some(user.id)) {
        return Ok(next.run(request).await);
    }
    Ok(redirect!(shelf::index).with("status", OTHER_ACCOUNT).into_response())
}

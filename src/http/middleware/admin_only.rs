use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::models::AdminPolicy;

/// The session guard loads the user on every request, so a demoted admin is refused at once.
#[middleware]
pub async fn require_admin(request: Request, next: Next) -> laravel::Result<Response> {
    request.authorize(AdminPolicy::access, ()).await?;

    Ok(next.run(request).await)
}

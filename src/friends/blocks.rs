//! People someone doesn't want to be found or asked by (story 8.3).

use serde::Serialize;

use crate::models::User;

/// Someone on the person's own list of blocked people.
#[derive(Debug, Serialize)]
pub struct Blocked {
    /// The block's, for undoing it. Not the person's.
    id: u64,
    username: Option<String>,
}

pub async fn blocked_by(_user: &User) -> laravel::Result<Vec<Blocked>> {
    Ok(Vec::new())
}

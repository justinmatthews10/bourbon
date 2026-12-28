//! Asking to be friends, and the answer (story 8.2).

use serde::Serialize;

use crate::models::User;

/// Someone who asked the person and waits for an answer.
#[derive(Debug, Serialize)]
pub struct Waiting {
    /// The request's.
    id: u64,
    /// Whoever asked.
    person_id: u64,
    name: String,
    username: Option<String>,
}

/// Newest first.
pub async fn waiting_for(_user: &User) -> laravel::Result<Vec<Waiting>> {
    Ok(Vec::new())
}

/// For the dot in the navigation, so it runs on every page.
pub async fn any_waiting(_user: &User) -> laravel::Result<bool> {
    Ok(false)
}

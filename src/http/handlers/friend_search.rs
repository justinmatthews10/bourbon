use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::catalog::search_text::SEARCH_LENGTH;
use crate::friends::requests;
use crate::models::User;

#[laravel::query]
pub struct Search {
    #[default]
    q: String,
}

pub async fn index(user: Authenticated<User>, Query(search): Query<Search>) -> laravel::Result<Page> {
    let q: String = search.q.trim().chars().take(SEARCH_LENGTH).collect();
    let found = requests::search(&user, &q).await?;
    Ok(inertia::render("Friends/Find", props! { q, found }))
}

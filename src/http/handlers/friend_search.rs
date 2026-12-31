use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::friends::share_url;
use crate::catalog::search_text::SEARCH_LENGTH;
use crate::friends::requests;
use crate::models::User;

#[laravel::query]
pub struct Search {
    #[default]
    q: String,
}

pub async fn index(user: Authenticated<User>, Query(search): Query<Search>) -> laravel::Result<Page> {
    // Some write a username with an @, as on a friend's page.
    let typed = search.q.trim().trim_start_matches('@');
    let q: String = typed.chars().take(SEARCH_LENGTH).collect();
    let found = requests::search(&user, &q).await?;
    Ok(inertia::render(
        "Friends/Find",
        props! {
            q,
            found,
            share_url => share_url(&user),
            sent => requests::sent_by(&user).await?,
        },
    ))
}

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::friend_settings;
use crate::friends::{blocks, feed, friends, requests};
use crate::models::User;

#[laravel::query]
pub struct Asked {
    /// Of the feed.
    #[default = 1_u64]
    page: u64,
}

pub async fn index(user: Authenticated<User>, Query(asked): Query<Asked>) -> laravel::Result<Page> {
    // Before reading the news: anything that comes in between then still gets its dot.
    feed::seen(&user).await?;
    let friends = friends(&user).await?;
    let feed = feed::page(&friends, asked.page).await?;

    Ok(inertia::render(
        "Friends/Index",
        props! {
            settings => friend_settings::of(&user),
            share_url => user.username.as_ref().map(|name| share_url(name)),
            requests => requests::waiting_for(&user).await?,
            blocked => blocks::blocked_by(&user).await?,
            friends => blocks::listed(&user, &friends)?,
            feed,
        },
    ))
}

/// Opens the page to add this person. A username has no character that an address would change.
fn share_url(username: &str) -> String {
    format!("{}/add/{username}", laravel::config().app.url.trim_end_matches('/'))
}

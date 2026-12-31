use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::friend_settings;
use crate::friends::{blocks, feed, friends, requests};
use crate::models::User;

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    // Before reading the news: anything that comes in between then still gets its dot.
    feed::seen(&user).await?;
    let friends = friends(&user).await?;

    Ok(inertia::render(
        "Friends/Index",
        props! {
            settings => friend_settings::of(&user),
            share_url => share_url(&user),
            requests => requests::waiting_for(&user).await?,
            blocked => blocks::blocked_by(&user).await?,
            friends => blocks::listed(&user, &friends)?,
            latest => feed::latest(&user, &friends).await?,
        },
    ))
}

/// Opens the page to add this person. `None` without a username, which has no character that an address would change.
pub(super) fn share_url(user: &User) -> Option<String> {
    let username = user.username.as_ref()?;
    Some(format!(
        "{}/add/{username}",
        laravel::config().app.url.trim_end_matches('/')
    ))
}

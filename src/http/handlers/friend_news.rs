use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::friends::{feed, friends};
use crate::models::User;

#[laravel::query]
pub struct Asked {
    #[default = 1_u64]
    page: u64,
}

pub async fn index(user: Authenticated<User>, Query(asked): Query<Asked>) -> laravel::Result<Page> {
    // Before reading the news: anything that comes in between then still gets its dot.
    feed::seen(&user).await?;
    let friends = friends(&user).await?;
    Ok(inertia::render(
        "Friends/News",
        props! { feed => feed::page(&user, &friends, asked.page).await? },
    ))
}

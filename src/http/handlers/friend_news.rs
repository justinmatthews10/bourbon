use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::friends::feed::{self, Feed};
use crate::friends::friends;
use crate::http::time_zone;
use crate::models::User;

#[laravel::query]
pub struct Asked {
    #[default = 1_u64]
    page: u64,
}

pub async fn index(user: Authenticated<User>, Query(asked): Query<Asked>, request: Request) -> laravel::Result<Page> {
    // Before reading the news: anything that comes in between then still gets its dot.
    feed::seen(&user).await?;
    let friends = friends(&user).await?;
    let Feed { lines, page, last_page } = feed::page(&user, &friends, asked.page, &time_zone::of(&request)).await?;
    Ok(inertia::render("Friends/News", props! { lines, page, last_page }))
}

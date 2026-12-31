//! The person's own page, the way their friends see it by the switches of now.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::{friend_stash, shelf};
use crate::friends::as_friends_see;
use crate::friends::profile::profile;
use crate::friends::stash::{self, Comparing};
use crate::models::User;
use crate::stash::listing::{Asked, Shelf};

/// Made by the same code as a friend's page. It leaves out what's about whoever looks: with nobody else here, there's
/// nothing to compare.
pub async fn show(user: Authenticated<User>, Query(asked): Query<Asked>) -> laravel::Result<Page> {
    let me = as_friends_see(&user);
    let shelf = Shelf::of_friend(&me, &user);
    let asked = stash::Asked::new(&me, &shelf, asked, Comparing::default());
    let page = shelf::one_page(&stash::bourbons(&user, &me, &shelf, &asked)).await?;
    let stoppers = shelf::stoppers_for(&shelf, &page).await?;

    Ok(inertia::render(
        "Friends/Preview",
        props! {
            profile => profile(&user, &me).await?,
            tab => asked.on_shelf.tab,
            q => &asked.on_shelf.q,
            filters => asked.filters(),
            sort => shelf.sort(),
            choices => shelf.choices().await?,
            bourbons => friend_stash::rows(None, &me, &shelf, page).await?,
            stoppers,
        },
    ))
}

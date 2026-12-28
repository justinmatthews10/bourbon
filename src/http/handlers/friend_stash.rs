use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use super::shelf::{self, Row};
use super::shelf_sort::Choice;
use crate::friends::friend;
use crate::friends::stash::{self, InCommon, Mine};
use crate::http::Id;
use crate::models::User;
use crate::stash::listing::{Asked, Shelf};

/// A whiskey in a friend's stash.
#[derive(Serialize)]
struct FriendsRow {
    #[serde(flatten)]
    theirs: Row,
    /// `None` when it isn't on the shelf of the person looking.
    mine: Option<Mine>,
}

pub async fn show(
    user: Authenticated<User>,
    Params(Id(id)): Params<Id>,
    Query(asked): Query<Asked>,
    Query(in_common): Query<InCommon>,
) -> laravel::Result<Page> {
    let friend = friend(&user, id).await?;
    let shelf = Shelf::of_friend(&friend, &user);
    let asked = stash::Asked::new(&friend, &shelf, asked, in_common);
    let page = shelf::one_page(&stash::bourbons(&user, &shelf, &asked)).await?;

    let mut mine = stash::mine(&user, &shelf::ids_on(&page)).await?;
    let stoppers = shelf::stoppers_for(&shelf, &page).await?;
    // Friends never see each other's photos.
    let rows = shelf::rows(&shelf, page, HashMap::new()).await?;
    let bourbons = rows.map(|theirs| FriendsRow {
        mine: mine.remove(&theirs.product_id),
        theirs,
    });
    let totals = stash::totals(&friend, &shelf).await?;

    Ok(inertia::render(
        "Friends/Show",
        props! {
            profile => stash::profile(&friend, &shelf, &totals).await?,
            tab => asked.on_shelf.tab,
            q => &asked.on_shelf.q,
            filters => asked.filters(),
            sort => shelf.sort(),
            choices => shelf.choices().await?,
            totals,
            bourbons,
            stoppers,
        },
    ))
}

/// The order is the person's own, the same one as for their own stash. It goes back to what the friend's page showed.
pub async fn update(
    user: Authenticated<User>,
    Params(Id(id)): Params<Id>,
    Query(asked): Query<Asked>,
    Query(in_common): Query<InCommon>,
    Valid(choice): Valid<Choice>,
) -> laravel::Result<Redirect> {
    let friend = friend(&user, id).await?;
    choice.remember(&user).await?;
    let asked = stash::Asked::new(&friend, &Shelf::of_friend(&friend, &user), asked, in_common);
    Ok(redirect!(show, id).with_query(&asked))
}

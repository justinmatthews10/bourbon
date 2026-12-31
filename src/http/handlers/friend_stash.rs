use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use serde::Serialize;

use super::shelf::{self, Row};
use super::shelf_sort::Choice;
use crate::friends::profile::profile;
use crate::friends::stash::{self, Comparing, Mine, Said};
use crate::friends::{Friend, friend};
use crate::http::Id;
use crate::models::{Product, User};
use crate::stash::listing::{Asked, Shelf};

/// The whiskey that the open page shows the details of. A header, because it's nothing for the address: only a next
/// page that doesn't list it needs it.
const IN_DETAILS: &str = "x-in-details";

/// A whiskey in a friend's stash.
#[derive(Serialize)]
pub(super) struct FriendsRow {
    #[serde(flatten)]
    theirs: Row,
    #[serde(flatten)]
    said: Said,
    /// `None` when it isn't on the shelf of the person looking.
    mine: Option<Mine>,
}

pub async fn show(
    user: Authenticated<User>,
    Params(Id(id)): Params<Id>,
    Query(asked): Query<Asked>,
    Query(comparing): Query<Comparing>,
    request: Request,
) -> laravel::Result<Page> {
    let friend = friend(&user, id).await?;
    let shelf = Shelf::of_friend(&friend, &user);
    let asked = stash::Asked::new(&friend, &shelf, asked, comparing);
    let page = shelf::one_page(&stash::bourbons(&user, &friend, &shelf, &asked)).await?;
    let in_details = request.header(IN_DETAILS).and_then(|id| id.parse().ok());
    let elsewhere = not_listed(&shelf, &page, in_details).await?;

    let stoppers = match shelf::stoppers_for(&shelf, &page).await? {
        None => shelf::stoppers_for(&shelf, &elsewhere).await?,
        found => found,
    };
    let in_details = rows(Some(&user), &friend, &shelf, elsewhere).await?;

    Ok(inertia::render(
        "Friends/Show",
        props! {
            profile => profile(&user, &friend).await?,
            tab => asked.on_shelf.tab,
            q => &asked.on_shelf.q,
            filters => asked.filters(),
            sort => shelf.sort(),
            choices => shelf.choices().await?,
            chips => stash::chips(&user, &friend, &shelf, &asked).await?,
            bourbons => rows(Some(&user), &friend, &shelf, page).await?,
            in_details => in_details.items().first(),
            stoppers,
        },
    ))
}

/// The whiskey in the details, if the page doesn't list it but the friend still shares it: it was on the page before, or
/// "New to you" is on and it just went on the wishlist. With at most one whiskey.
async fn not_listed(
    shelf: &Shelf,
    page: &Paginator<Product>,
    in_details: Option<i64>,
) -> laravel::Result<Paginator<Product>> {
    let id = in_details.and_then(|id| u64::try_from(id).ok());
    let id = id.filter(|id| !shelf::ids_on(page).contains(id));
    // No whiskey has id 0.
    let found = Product::query().filter(shelf.holds(None) & Product::id.eq(id.unwrap_or(0)));
    found
        .with(Product::image)
        .order_by(Product::id)
        .paginate(1)
        .page(1)
        .await
}

/// `viewer` is who has something of it themselves. `None` on the friend's own preview.
pub(super) async fn rows(
    viewer: Option<&User>,
    friend: &Friend,
    shelf: &Shelf,
    page: Paginator<Product>,
) -> laravel::Result<Paginator<FriendsRow>> {
    let ids = shelf::ids_on(&page);
    let mut mine = match viewer {
        Some(viewer) => stash::mine(viewer, &ids).await?,
        None => HashMap::new(),
    };
    let mut said = stash::said(friend, &ids).await?;
    // Friends never see each other's photos.
    let rows = shelf::rows(shelf, page, HashMap::new()).await?;
    Ok(rows.map(|theirs| FriendsRow {
        said: said.remove(&theirs.product_id).unwrap_or_default(),
        mine: mine.remove(&theirs.product_id),
        theirs,
    }))
}

/// The order is the person's own, the same one as for their own stash. It goes back to what the friend's page showed.
pub async fn update(
    user: Authenticated<User>,
    Params(Id(id)): Params<Id>,
    Query(asked): Query<Asked>,
    Query(comparing): Query<Comparing>,
    Valid(choice): Valid<Choice>,
) -> laravel::Result<Redirect> {
    let friend = friend(&user, id).await?;
    choice.remember(&user).await?;
    let asked = stash::Asked::new(&friend, &Shelf::of_friend(&friend, &user), asked, comparing);
    Ok(redirect!(show, id).with_query(&asked))
}

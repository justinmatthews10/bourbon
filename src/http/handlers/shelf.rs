use std::collections::HashMap;

use laravel::db::Builder;
use laravel::inertia::{self, Page, props};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use serde::Serialize;

use super::catalog::{self, Mashbill, ProductSummary};
use crate::models::{Product, ShelfState, User};
use crate::photos;
use crate::stash::ShelfLine;
use crate::stash::listing::{Asked, Shelf};
use crate::stash::stoppers::{self, Stopper};

/// The same in the list and the grid, so changing the view keeps the place. It fills rows of 5 and of 8.
const PER_PAGE: u64 = 40;

/// For a tap that goes back to the page it was made on: the message then sticks to the top of the screen, and the page
/// stays where it was scrolled to.
pub fn stay_put(status: impl Into<String>) -> laravel::Result<Redirect> {
    inertia::flash("stays", true)?;
    Ok(Redirect::back().with("status", status.into()))
}

/// A bourbon in someone's stash: one's own, or a friend's.
#[derive(Serialize)]
pub(super) struct Row {
    #[serde(skip)]
    pub(super) product_id: u64,
    #[serde(flatten)]
    product: ProductSummary,
    mashbill: Option<Mashbill>,
    /// The latest rating of whoever's stash it is, 0.5 to 5. `None` without one.
    my_rating: Option<String>,
    /// A link to their own photo of one of their bottles. Friends never get one.
    my_photo_url: Option<String>,
    /// Whether its stopper has a letter that counts toward the set.
    has_stopper_letter: bool,
    #[serde(flatten)]
    line: Option<ShelfLine>,
}

#[derive(Default, Serialize)]
struct Totals {
    owned: i64,
    tasted: i64,
    wishlist: i64,
}

#[laravel::auth::page(home)]
pub async fn index(user: Authenticated<User>, Query(asked): Query<Asked>) -> laravel::Result<Page> {
    let asked = asked.tidied();
    let shelf = Shelf::own(&user);
    let page = one_page(&shelf.bourbons(&asked)).await?;

    let my_photos = photos::of_bourbons(&user, &ids_on(&page)).await?;
    let stoppers = stoppers_for(&shelf, &page).await?;
    let bourbons = rows(&shelf, page, my_photos).await?;

    Ok(inertia::render(
        "Shelf/Index",
        props! {
            tab => asked.tab,
            q => &asked.q,
            filters => asked.filters(),
            sort => shelf.sort(),
            choices => shelf.choices().await?,
            totals => totals(&shelf).await?,
            bourbons,
            stoppers,
        },
    ))
}

/// What one page says about each bourbon on it.
pub(super) async fn rows(
    shelf: &Shelf,
    page: Paginator<Product>,
    mut own_photos: HashMap<u64, String>,
) -> laravel::Result<Paginator<Row>> {
    let ids = ids_on(&page);
    let mut lines = shelf.lines(&ids).await?;
    let mut ratings = shelf.latest_ratings(&ids).await?;
    let mut photo_urls = catalog::photo_urls(page.items()).await?;
    Ok(page.map(|product| Row {
        product_id: product.id,
        my_rating: ratings.remove(&product.id),
        my_photo_url: own_photos.remove(&product.id),
        line: lines.remove(&product.id),
        mashbill: Mashbill::of(&product),
        has_stopper_letter: stoppers::has_letter(&product),
        product: ProductSummary::new(&product, photo_urls.remove(&product.id)),
    }))
}

/// The set, if there's a whiskey on the page to show it with.
pub(super) async fn stoppers_for(shelf: &Shelf, page: &Paginator<Product>) -> laravel::Result<Option<Vec<Stopper>>> {
    if page.items().iter().any(stoppers::has_letter) {
        shelf.stoppers().await
    } else {
        Ok(None)
    }
}

pub(super) fn ids_on(page: &Paginator<Product>) -> Vec<u64> {
    page.items().iter().map(|product| product.id).collect()
}

/// With their pictures, the page that the address asks for.
pub(super) async fn one_page(bourbons: &Builder<Product>) -> laravel::Result<Paginator<Product>> {
    let bourbons = || bourbons.clone().with(Product::image).paginate(PER_PAGE);
    let page = bourbons().await?;
    // The last one on the last page can move to another tab. Not a redirect, which would lose the message about it.
    if page.current_page() > page.last_page() {
        return bourbons().page(page.last_page()).await;
    }
    Ok(page)
}

async fn totals(shelf: &Shelf) -> laravel::Result<Totals> {
    let mut totals = Totals::default();
    for (state, count) in shelf.totals().await? {
        match state {
            ShelfState::Owned => totals.owned = count,
            ShelfState::Tasted => totals.tasted = count,
            ShelfState::Wishlist => totals.wishlist = count,
        }
    }
    Ok(totals)
}

use laravel::db::Builder;
use laravel::inertia::{self, Page, props};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use serde::Serialize;

use super::catalog::{self, Mashbill, ProductSummary};
use super::tastings;
use crate::models::{Product, ShelfState, User};
use crate::photos;
use crate::stash::listing::{Asked, Shelf};
use crate::stash::{ShelfLine, shelf_lines};

/// The same in the list and the grid, so changing the view keeps the place. It fills rows of 5 and of 8.
const PER_PAGE: u64 = 40;

/// For a tap that goes back to the page it was made on: the message then sticks to the top of the screen, and the page
/// stays where it was scrolled to.
pub fn stay_put(status: impl Into<String>) -> laravel::Result<Redirect> {
    inertia::flash("stays", true)?;
    Ok(Redirect::back().with("status", status.into()))
}

#[derive(Serialize)]
struct Row {
    #[serde(flatten)]
    product: ProductSummary,
    mashbill: Option<Mashbill>,
    /// The person's latest rating, 0.5 to 5. `None` without one.
    my_rating: Option<String>,
    /// A link to their own photo of one of their bottles.
    my_photo_url: Option<String>,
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

    let ids: Vec<_> = page.items().iter().map(|product| product.id).collect();
    let mut lines = shelf_lines(&user, &ids).await?;
    let mut ratings = tastings::latest(&user, &ids).await?;
    let mut my_photos = photos::of_bourbons(&user, &ids).await?;
    let mut photo_urls = catalog::photo_urls(page.items()).await?;
    let bourbons = page.map(|product| Row {
        my_rating: ratings.remove(&product.id),
        my_photo_url: my_photos.remove(&product.id),
        line: lines.remove(&product.id),
        mashbill: Mashbill::of(&product),
        product: ProductSummary::new(&product, photo_urls.remove(&product.id)),
    });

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
        },
    ))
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

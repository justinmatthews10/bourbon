use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use super::tastings;
use crate::models::{ShelfEntry, ShelfState, User};
use crate::stash::{ShelfLine, shelf_lines};

const PER_PAGE: u64 = 20;

#[laravel::query]
pub struct Filters {
    #[default = ShelfState::Owned]
    tab: ShelfState,
}

/// For a tap that goes back to the page it was made on: the message then sticks to the top of the screen, and the page
/// stays where it was scrolled to.
pub fn stay_put(status: impl Into<String>) -> laravel::Result<Redirect> {
    inertia::flash("stays", true)?;
    Ok(Redirect::back().with("status", status.into()))
}

#[derive(Serialize)]
struct Row {
    /// The bourbon's.
    id: u64,
    name: String,
    brand: String,
    /// The person's latest rating, 0.5 to 5. `None` without one.
    my_rating: Option<String>,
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
pub async fn index(user: Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    let entries = || {
        user.shelf_entries()
            .filter(ShelfEntry::state.eq(filters.tab))
            .with(ShelfEntry::product)
            .order_by(ShelfEntry::created_at.desc())
            .order_by(ShelfEntry::id.desc())
            .paginate(PER_PAGE)
    };
    let mut page = entries().await?;
    // The last one on the last page can move to another tab. Not a redirect, which would lose the message about it.
    if page.current_page() > page.last_page() {
        page = entries().page(page.last_page()).await?;
    }

    let ids: Vec<_> = page.items().iter().map(|entry| entry.product_id).collect();
    let mut lines = shelf_lines(&user, &ids).await?;
    let mut ratings = tastings::latest(&user, &ids).await?;
    let bourbons = page.map(|entry| Row {
        id: entry.product.id,
        name: entry.product.name.clone(),
        brand: entry.product.brand.clone(),
        my_rating: ratings.remove(&entry.product_id),
        line: lines.remove(&entry.product_id),
    });

    Ok(inertia::render(
        "Shelf/Index",
        props! { tab => filters.tab, totals => totals(&user).await?, bourbons },
    ))
}

async fn totals(user: &User) -> laravel::Result<Totals> {
    let counts: Vec<(ShelfState, i64)> = db::table("shelf_entries")
        .filter(col("user_id").eq(user.id))
        .select(("state", col("*").count()))
        .group_by(["state"])
        .get()
        .await?;
    let mut totals = Totals::default();
    for (state, count) in counts {
        match state {
            ShelfState::Owned => totals.owned = count,
            ShelfState::Tasted => totals.tasted = count,
            ShelfState::Wishlist => totals.wishlist = count,
        }
    }
    Ok(totals)
}

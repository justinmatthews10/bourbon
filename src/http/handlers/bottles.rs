use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::Serialize;
use serde_json::json;

use super::catalog;
use crate::models::{Bottle, BottleStatus, Product, Release, ShelfState, User};
use crate::stash::bottles::{self, Changes};
use crate::stash::shelf;

/// One bottle on the bourbon's page.
#[derive(Serialize)]
struct BottleLine {
    id: u64,
    status: BottleStatus,
    release: Option<String>,
    /// `None` means not known, which isn't the same as free.
    price: Option<String>,
    store: Option<String>,
    purchase_date: Option<Date>,
    size_ml: i16,
    opened_on: Option<Date>,
    finished_on: Option<Date>,
}

#[derive(Serialize)]
pub struct OnShelf {
    /// `None` means it isn't on the person's shelf.
    state: Option<ShelfState>,
    /// Bottles or tastings that have to be removed before the bourbon can leave the shelf.
    has_history: bool,
    /// Open ones first, then sealed, then finished with the latest on top.
    bottles: Vec<BottleLine>,
}

/// What the bourbon's page says about the person's own bottles.
pub async fn on_shelf(user: &User, product: &Product) -> laravel::Result<OnShelf> {
    let mut bottles = user
        .bottles()
        .filter(Bottle::product_id.eq(product.id))
        .with(Bottle::release)
        .order_by(Bottle::finished_on.desc())
        .order_by(Bottle::id)
        .get()
        .await?;
    bottles.sort_by_key(|bottle| match bottle.status {
        BottleStatus::Open => 0,
        BottleStatus::Sealed => 1,
        BottleStatus::Finished => 2,
    });

    Ok(OnShelf {
        state: shelf::entry(user, product.id).await?.map(|entry| entry.state),
        has_history: shelf::has_history(user, product.id).await?,
        bottles: bottles.iter().map(line).collect(),
    })
}

/// The bottle's release has to be loaded.
fn line(bottle: &Bottle) -> BottleLine {
    BottleLine {
        id: bottle.id,
        status: bottle.status,
        release: bottle.release.as_ref().map(|release| release.label.clone()),
        price: bottle.price.as_ref().map(ToString::to_string),
        store: bottle.store.clone(),
        purchase_date: bottle.purchase_date,
        size_ml: bottle.size_ml,
        opened_on: bottle.opened_on,
        finished_on: bottle.finished_on,
    }
}

pub async fn edit(user: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Page> {
    let bottle = user.bottles().with(Bottle::product).find_or_fail(id).await?;
    let mut product = (*bottle.product).clone();
    product
        .load(Product::releases.query(|releases| releases.order_by(Release::label).order_by(Release::id)))
        .await?;

    Ok(inertia::render(
        "Bottles/Edit",
        props! {
            product => json!({ "id": product.id, "name": product.name }),
            releases => catalog::release_lines(&product),
            bottle => json!({
                "id": bottle.id,
                "version": bottle.updated_at,
                "status": bottle.status,
                "release_id": bottle.release_id,
                "price": bottle.price.as_ref().map(ToString::to_string),
                "store": bottle.store,
                "purchase_date": bottle.purchase_date,
                "size_ml": bottle.size_ml,
                "opened_on": bottle.opened_on,
                "finished_on": bottle.finished_on,
            }),
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Rest {
    #[validate(invalid = "Enter a date.")]
    opened_on: Option<Date>,
    #[validate(invalid = "Enter a date.")]
    finished_on: Option<Date>,
    shown_version: Option<Timestamp>,
}

pub async fn update(user: Authenticated<User>, Params(id): Params<u64>, request: Request) -> laravel::Result<Redirect> {
    // The "Add bottle" form's own struct, so its limits and messages hold here too.
    let details = request.validate().await?;
    let rest: Rest = request.validate().await?;
    let changes = Changes {
        details,
        opened_on: rest.opened_on,
        finished_on: rest.finished_on,
    };

    Ok(match bottles::change(&user, id, rest.shown_version, &changes).await? {
        Some(bottle) => redirect!(catalog::show, bottle.product_id).with("status", "The bottle is saved."),
        None => redirect!(edit, id).with(
            "status",
            "This bottle changed after you opened the page, so nothing was saved. This is how it is now.",
        ),
    })
}

#[laravel::input]
#[validate(authenticated)]
pub struct Shown {
    shown_version: Option<Timestamp>,
}

pub async fn destroy(
    user: Authenticated<User>,
    Params(id): Params<u64>,
    Valid(page): Valid<Shown>,
) -> laravel::Result<Redirect> {
    let Some(removed) = bottles::remove(&user, id, page.shown_version).await? else {
        return Ok(redirect!(edit, id).with(
            "status",
            "This bottle changed after you opened the page, so it wasn't removed. This is how it is now.",
        ));
    };
    let name = Product::find_or_fail(removed.product_id).await?.name;
    let status = match removed.state {
        Some(ShelfState::Owned) => "The bottle is removed.".to_owned(),
        Some(ShelfState::Tasted) => format!("The bottle is removed. {name} is under Tasted."),
        Some(ShelfState::Wishlist) => format!("The bottle is removed. {name} is on your wishlist."),
        None => format!("The bottle is removed, and {name} is off your shelf."),
    };
    Ok(redirect!(catalog::show, removed.product_id).with("status", status))
}

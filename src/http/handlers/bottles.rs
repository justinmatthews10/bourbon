use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::json;

use super::catalog;
use crate::http::Id;
use crate::models::{Bottle, BottleStatus, Product, ShelfState, StopperLetter, User};
use crate::photos::{self, PhotoLink};
use crate::stash::bottles::{self, Changes};
use crate::stash::{amount_as_typed, as_typed, shelf, shelf_lines, stoppers};

const PER_PAGE: u64 = 10;

/// What a person can fill in or change about one bottle, on its own page and in the list on the bourbon's.
#[derive(Serialize)]
struct BottleDetails {
    id: u64,
    status: BottleStatus,
    /// `None` means not known, which isn't the same as free.
    price: Option<String>,
    store: Option<String>,
    purchase_date: Option<Date>,
    size_ml: i16,
    opened_on: Option<Date>,
    finished_on: Option<Date>,
    stopper_letter: Option<StopperLetter>,
    photo: Option<PhotoLink>,
}

impl BottleDetails {
    fn new(bottle: &Bottle, photo: Option<PhotoLink>) -> Self {
        Self {
            id: bottle.id,
            status: bottle.status,
            price: bottle.price.as_ref().map(ToString::to_string),
            store: bottle.store.clone(),
            purchase_date: bottle.purchase_date,
            size_ml: bottle.size_ml,
            opened_on: bottle.opened_on,
            finished_on: bottle.finished_on,
            stopper_letter: bottle.stopper_letter,
            photo,
        }
    }
}

/// One bottle on the bourbon's page.
#[derive(Serialize)]
struct BottleLine {
    #[serde(flatten)]
    details: BottleDetails,
    /// What the release's label says.
    release: Option<String>,
}

#[derive(Serialize)]
struct EditedBottle {
    #[serde(flatten)]
    details: BottleDetails,
    release_id: Option<u64>,
    /// `None` means the store price counts. Only this page shows it, and only to the bottle's owner.
    own_value: Option<String>,
    version: Timestamp,
}

#[derive(Serialize)]
pub struct OnShelf {
    /// `None` means it isn't on the person's shelf.
    state: Option<ShelfState>,
    /// Bottles or tastings that have to be removed before the bourbon can leave the shelf.
    has_history: bool,
    sealed: i64,
    open: i64,
    finished: i64,
    /// Open ones first, then sealed with the newest on top, then finished with the latest on top.
    bottles: Vec<BottleLine>,
    page: u64,
    last_page: u64,
}

/// What the bourbon's page says about the person's own bottles. The page number comes from `?bottles=` in the address.
pub async fn on_shelf(user: &User, product: &Product) -> laravel::Result<OnShelf> {
    let in_order = || {
        user.bottles()
            .filter(Bottle::product_id.eq(product.id))
            .with(Bottle::release)
            .order_by(bottles::open_first())
            .order_by(Bottle::finished_on.desc())
            .order_by(Bottle::id.desc())
            .paginate(PER_PAGE)
            .page_name("bottles")
    };
    let mut found = in_order().await?;
    // The last page can be gone after its only bottle was removed.
    if found.current_page() > found.last_page() {
        found = in_order().page(found.last_page()).await?;
    }
    let line = shelf_lines(user, &[product.id]).await?.remove(&product.id);
    let count = |of: fn(&crate::stash::ShelfLine) -> i64| line.as_ref().map_or(0, of);

    let ids: Vec<_> = found.items().iter().map(|bottle| bottle.id).collect();
    let mut photos = photos::of_bottles(user, &ids).await?;

    Ok(OnShelf {
        state: line.as_ref().map(|line| line.state),
        has_history: shelf::has_history(user, product.id).await?,
        sealed: count(|line| line.sealed),
        open: count(|line| line.open),
        finished: count(|line| line.finished),
        bottles: found
            .items()
            .iter()
            .map(|bottle| BottleLine {
                details: BottleDetails::new(bottle, photos.remove(&bottle.id)),
                release: bottle.release.as_ref().map(|release| release.label.clone()),
            })
            .collect(),
        page: found.current_page(),
        last_page: found.last_page(),
    })
}

pub async fn edit(user: Authenticated<User>, Params(Id(id)): Params<Id>) -> laravel::Result<Page> {
    let bottle = user.bottles().with(Bottle::product).find_or_fail(id).await?;
    let mut product = (*bottle.product).clone();
    product.load_releases().await?;
    let photo = photos::of_bottles(&user, &[id]).await?.remove(&id);

    Ok(inertia::render(
        "Bottles/Edit",
        props! {
            product => json!({ "id": product.id, "name": product.name }),
            releases => catalog::release_lines(&product),
            stoppers => stoppers::letters_for(&user, &product, Some(id)).await?,
            bottle => EditedBottle {
                details: BottleDetails::new(&bottle, photo),
                release_id: bottle.release_id,
                own_value: bottle.own_value.as_ref().map(ToString::to_string),
                version: bottle.updated_at,
            },
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Rest {
    /// The same limits as a price.
    #[validate(decimal(0, 2).message("Enter an amount from 0 to 999,999.99, like 45.50."), between(0, 999_999.99).message("Enter an amount from 0 to 999,999.99, like 45.50."), invalid = "Enter an amount from 0 to 999,999.99, like 45.50.")]
    own_value: Option<Decimal>,
    #[validate(invalid = "Enter a date.")]
    opened_on: Option<Date>,
    #[validate(invalid = "Enter a date.")]
    finished_on: Option<Date>,
    shown_version: Option<Timestamp>,
}

pub async fn update(
    user: Authenticated<User>,
    Params(Id(id)): Params<Id>,
    mut request: Request,
) -> laravel::Result<Redirect> {
    request.transform_input(|form| {
        as_typed(form);
        amount_as_typed(form, "own_value");
    });
    // The "Add bottle" form's own struct, so its limits and messages hold here too.
    let details = request.validate().await?;
    let rest: Rest = request.validate().await?;
    let changes = Changes {
        details,
        own_value: rest.own_value,
        opened_on: rest.opened_on,
        finished_on: rest.finished_on,
    };

    match bottles::change(&user, id, rest.shown_version, &changes).await? {
        Some(bottle) => Ok(redirect!(catalog::show, bottle.product_id).with("status", "The bottle is saved.")),
        // An error, not a status: the page then keeps what was typed.
        None => invalid!(form => "This bottle changed after you opened the page, so nothing was saved. What you \
                                  entered is still here. Save again to replace the newer version."),
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct Shown {
    shown_version: Option<Timestamp>,
}

pub async fn destroy(
    user: Authenticated<User>,
    Params(Id(id)): Params<Id>,
    Valid(page): Valid<Shown>,
) -> laravel::Result<Redirect> {
    let Some(removed) = bottles::remove(&user, id, page.shown_version).await? else {
        // Not back to its own page: the form there would keep the old details, and save them over the newer ones.
        let bottle = user.bottles().find_or_fail(id).await?;
        return Ok(redirect!(catalog::show, bottle.product_id).with(
            "status",
            "This bottle changed after you opened the page, so it wasn't removed. This is how it is now.",
        ));
    };
    let name = Product::find_or_fail(removed.product_id).await?.name;
    let status = match removed.state {
        Some(ShelfState::Owned) => "The bottle is removed.".to_owned(),
        Some(ShelfState::Tasted) => {
            let tab = shelf::tab_without_bottles_left(&user, removed.product_id).await?;
            format!("The bottle is removed. {name} is under {tab}.")
        }
        Some(ShelfState::Wishlist) => format!("The bottle is removed. {name} is on your wishlist."),
        None => format!("The bottle is removed, and {name} is out of your stash."),
    };
    Ok(redirect!(catalog::show, removed.product_id).with("status", status))
}

use laravel::inertia::{self, props};
use laravel::prelude::*;
use serde_json::json;

use super::catalog;
use crate::catalog::kept_product;
use crate::models::{Product, Release, ShelfState, User};
use crate::stash::shelf::{self, Chosen, TakenOff};
use crate::stash::{NewBottles, bottles};

const CHANGED: &str = "Your shelf changed after you opened that page, so nothing was changed. This is how it is now.";

#[laravel::query]
pub struct Start {
    /// The choice that's made already when the page opens.
    state: Option<ShelfState>,
}

/// Choosing between Owned, Tasted and Wishlist, with the bottle's details for Owned.
pub async fn create(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    Query(start): Query<Start>,
) -> laravel::Result<Response> {
    let Some(mut product) = bourbon(&user, id).await? else {
        return Ok(redirect!(catalog::show, id).into_response());
    };
    product
        .load(Product::releases.query(|releases| releases.order_by(Release::label).order_by(Release::id)))
        .await?;
    let shown = shelf::entry(&user, product.id).await?.map(|entry| entry.state);

    Ok(inertia::render(
        "Shelf/Add",
        props! {
            product => json!({ "id": product.id, "name": product.name }),
            releases => catalog::release_lines(&product),
            shown,
            shown_newest => bottles::newest(&user, product.id).await?,
            start => start.state,
        },
    )
    .into_response())
}

/// `None` if it was merged: its page knows which one was kept. A 404 if the person can't see it.
async fn bourbon(user: &User, id: i64) -> laravel::Result<Option<Product>> {
    if kept_product::kept_id(id).await?.is_some() {
        return Ok(None);
    }
    let visible = Product::query().filter(Product::visible_to(user));
    visible.find_or_fail(id).await.map(Some)
}

#[laravel::input]
#[validate(authenticated)]
pub struct Choice {
    #[validate(required.message("Choose Owned, Tasted or Wishlist."), invalid = "Choose Owned, Tasted or Wishlist.")]
    state: Option<ShelfState>,
    /// The state the page showed, empty if the bourbon wasn't on the shelf.
    shown: Option<ShelfState>,
    /// For the buttons in the list on the stash page.
    #[serde(default)]
    stay: bool,
}

pub async fn store(user: Authenticated<User>, Params(id): Params<i64>, request: Request) -> laravel::Result<Redirect> {
    let Some(product) = bourbon(&user, id).await? else {
        return Ok(redirect!(catalog::show, id));
    };
    let choice: Choice = request.validate().await?;

    let outcome = match choice.state {
        Some(ShelfState::Tasted) => shelf::mark_tasted(&user, product.id, choice.shown).await?,
        Some(ShelfState::Wishlist) => shelf::put_on_wishlist(&user, product.id, choice.shown).await?,
        Some(ShelfState::Owned) | None => return add_bottles(&user, &product, &request.validate().await?).await,
    };
    let status = match outcome {
        Chosen::Done if choice.state == Some(ShelfState::Wishlist) => format!("{} is on your wishlist.", product.name),
        Chosen::Done => format!("{} is marked as tasted.", product.name),
        Chosen::HasBottles => format!(
            "You have a sealed or open bottle of {}, so it stays Owned. Nothing was changed.",
            product.name
        ),
        Chosen::Changed => CHANGED.to_owned(),
    };

    let page = if choice.stay {
        Redirect::back()
    } else {
        redirect!(catalog::show, product.id)
    };
    Ok(page.with("status", status))
}

async fn add_bottles(user: &User, product: &Product, new: &NewBottles) -> laravel::Result<Redirect> {
    let status = match bottles::add(user, product.id, new).await? {
        None => {
            "Nothing was added this time. Either the form was sent twice, or your bottles changed after you opened \
                 it. This is how it is now."
                .to_owned()
        }
        Some(added) if added.state_before == Some(ShelfState::Wishlist) => {
            format!("Found it. {} moved to your stash.", product.name)
        }
        Some(added) if added.bottles.len() > 1 => format!("Added {} bottles to your stash.", added.bottles.len()),
        Some(_) => "Added to your stash.".to_owned(),
    };
    Ok(redirect!(catalog::show, product.id).with("status", status))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Shown {
    #[validate(required)]
    shown: Option<ShelfState>,
}

pub async fn destroy(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(page): Valid<Shown>,
) -> laravel::Result<Redirect> {
    let Some(product) = bourbon(&user, id).await? else {
        return Ok(redirect!(catalog::show, id));
    };
    let outcome = match page.shown {
        Some(shown) => shelf::take_off(&user, product.id, shown).await?,
        None => TakenOff::Changed,
    };
    let status = match outcome {
        TakenOff::Gone if page.shown == Some(ShelfState::Wishlist) => format!("{} is off your wishlist.", product.name),
        TakenOff::Gone => format!("{} is off your shelf.", product.name),
        TakenOff::NowTasted => format!("{} is off your wishlist, and under Tasted now.", product.name),
        TakenOff::HasHistory => format!(
            "{} still has bottles or tastings. Remove those first, then you can take it off your shelf.",
            product.name
        ),
        TakenOff::Changed => CHANGED.to_owned(),
    };
    Ok(redirect!(catalog::show, product.id).with("status", status))
}

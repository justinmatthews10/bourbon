use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::json;

use super::catalog;
use super::shelf::stay_put;
use crate::catalog::kept_product;
use crate::models::{Product, ShelfState, User};
use crate::stash::shelf::{self, Chosen, TakenOff};
use crate::stash::{NewBottles, as_typed, bottles, stoppers};

const CHANGED: &str = "Your stash changed after you opened that page, so nothing was changed. This is how it is now.";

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
    product.load_releases().await?;
    let shown = shelf::entry(&user, product.id).await?.map(|entry| entry.state);

    Ok(inertia::render(
        "Shelf/Add",
        props! {
            product => json!({ "id": product.id, "name": product.name }),
            releases => catalog::release_lines(&product),
            stoppers => stoppers::letters_for(&user, &product, None).await?,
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

pub async fn store(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    mut request: Request,
) -> laravel::Result<Redirect> {
    request.transform_input(as_typed);
    let Some(product) = bourbon(&user, id).await? else {
        let choice: Choice = request.validate().await?;
        return if choice.state == Some(ShelfState::Owned) {
            bottle_not_saved(id).await
        } else {
            nothing_changed(id).await
        };
    };
    let choice: Choice = request.validate().await?;

    let outcome = match choice.state {
        Some(ShelfState::Tasted) => shelf::mark_tasted(&user, product.id, choice.shown).await?,
        Some(ShelfState::Wishlist) => shelf::put_on_wishlist(&user, product.id, choice.shown).await?,
        Some(ShelfState::Owned) | None => return add_bottles(&user, &product, &request.validate().await?).await,
    };
    let status = match outcome {
        Chosen::Done if choice.state == Some(ShelfState::Wishlist) => format!("{} is on your wishlist.", product.name),
        Chosen::Done => {
            inertia::flash("rate", product.id)?;
            match shelf::tab_without_bottles_left(&user, product.id).await? {
                "Finished" => format!(
                    "{} is under Finished, because you finished a bottle of it.",
                    product.name
                ),
                _ => format!("{} is marked as tasted.", product.name),
            }
        }
        Chosen::HasBottles => format!(
            "You have a sealed or open bottle of {}, so it stays Owned. Nothing was changed.",
            product.name
        ),
        Chosen::Changed if was_merged(&product).await? => return nothing_changed(id).await,
        Chosen::Changed => CHANGED.to_owned(),
    };

    if choice.stay {
        stay_put(status)
    } else {
        Ok(redirect!(catalog::show, product.id).with("status", status))
    }
}

async fn add_bottles(user: &User, product: &Product, new: &NewBottles) -> laravel::Result<Redirect> {
    let page = redirect!(catalog::show, product.id);
    let Some(added) = bottles::add(user, product.id, new).await? else {
        if was_merged(product).await? {
            return bottle_not_saved(product.id.cast_signed()).await;
        }
        return Ok(page.with(
            "status",
            "Nothing was added this time. Either the form was sent twice, or your bottles changed after you opened it. \
             This is how it is now.",
        ));
    };
    let message = if added.state_before == Some(ShelfState::Wishlist) {
        format!("Found it. {} moved to your stash.", product.name)
    } else if added.bottles.len() > 1 {
        format!(
            "Added {} bottles of {} to your stash.",
            added.bottles.len(),
            product.name
        )
    } else {
        format!("Added {} to your stash.", product.name)
    };
    // Not a `status`: the browser keeps that with the page, and shows it again after Back.
    inertia::flash("added", json!({ "product": product.id, "message": message }))?;
    Ok(page)
}

/// A merge can finish between looking the bourbon up and changing something about it.
async fn was_merged(product: &Product) -> laravel::Result<bool> {
    Ok(kept_product::kept_id(product.id.cast_signed()).await?.is_some())
}

/// For a merged bourbon: to the kept one's form. An error, not a status, so the page keeps what was typed.
async fn bottle_not_saved(merged_id: i64) -> laravel::Result<Redirect> {
    let kept_id = kept_product::kept_id(merged_id).await?.or_abort(404)?;
    let problem = "That whiskey was a duplicate, so your bottle wasn't saved. This is the one we kept. Save again to \
                   add it here.";
    Ok(redirect!(create, kept_id).with_errors(InvalidInput::new().with("form", problem)))
}

/// For a merged bourbon: to the kept one's page.
async fn nothing_changed(merged_id: i64) -> laravel::Result<Redirect> {
    let kept_id = kept_product::kept_id(merged_id).await?.or_abort(404)?;
    let status = "That whiskey was a duplicate, so nothing was changed. This is the one we kept.";
    Ok(redirect!(catalog::show, kept_id).with("status", status))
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
        return nothing_changed(id).await;
    };
    let outcome = match page.shown {
        Some(shown) => shelf::take_off(&user, product.id, shown).await?,
        None => TakenOff::Changed,
    };
    let status = match outcome {
        TakenOff::Gone if page.shown == Some(ShelfState::Wishlist) => format!("{} is off your wishlist.", product.name),
        TakenOff::Gone => format!("{} is out of your stash.", product.name),
        TakenOff::NowTasted => {
            let tab = shelf::tab_without_bottles_left(&user, product.id).await?;
            format!("{} is off your wishlist, and under {tab} now.", product.name)
        }
        TakenOff::HasHistory => format!(
            "{} still has bottles or tastings. Remove those first, then you can take it out of your stash.",
            product.name
        ),
        TakenOff::Changed if was_merged(&product).await? => return nothing_changed(id).await,
        TakenOff::Changed => CHANGED.to_owned(),
    };
    Ok(redirect!(catalog::show, product.id).with("status", status))
}

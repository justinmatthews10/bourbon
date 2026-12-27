use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use laravel::validation::{InvalidInput, invalid};
use serde::Serialize;
use serde_json::json;

use super::catalog;
use super::shelf::stay_put;
use crate::catalog::kept_product;
use crate::http::Id;
use crate::models::{FlavorTag, Product, Tasting, User};
use crate::stash::tastings::{self, Rated, TastingForm};

const PER_PAGE: u64 = 10;

/// What a page needs to show someone's own ratings of one bourbon, and to add one.
#[derive(Serialize)]
pub struct History {
    latest: Option<String>,
    average: Option<String>,
    total: i64,
    /// Sent back with a new rating, so the same form sent twice is saved once.
    shown_newest: u64,
    items: Vec<TastingLine>,
    page: u64,
    last_page: u64,
    flavor_tags: Vec<FlavorTag>,
}

#[derive(Serialize)]
struct TastedRelease {
    id: u64,
    label: String,
}

/// One tasting, in the history and on its own page.
#[derive(Serialize)]
struct TastingLine {
    id: u64,
    version: Timestamp,
    /// "0.5" to "5".
    stars: String,
    tasted_on: Date,
    release: Option<TastedRelease>,
    nose: Option<String>,
    palate: Option<String>,
    finish: Option<String>,
    flavor_tags: Vec<FlavorTag>,
}

/// Newest first. The page number comes from `?tastings=` in the address.
pub async fn history(user: &User, product_id: u64) -> laravel::Result<History> {
    let newest_first = || {
        tastings::of_bourbon(user, product_id)
            .with((Tasting::release, Tasting::flavor_tags))
            .order_by(Tasting::tasted_on.desc())
            .order_by(Tasting::id.desc())
            .paginate(PER_PAGE)
            .page_name("tastings")
    };
    let mut found = newest_first().await?;
    // The last page can be gone after its only tasting was removed.
    if found.current_page() > found.last_page() {
        found = newest_first().page(found.last_page()).await?;
    }
    let rating = tastings::ratings(user, &[product_id]).await?.remove(&product_id);

    Ok(History {
        latest: rating.as_ref().map(|rating| rating.latest.normalized().to_string()),
        average: rating.as_ref().map(|rating| rating.average.normalized().to_string()),
        total: rating.map_or(0, |rating| rating.tastings),
        shown_newest: tastings::newest(user, product_id).await?,
        items: found.items().iter().map(line).collect(),
        page: found.current_page(),
        last_page: found.last_page(),
        flavor_tags: flavor_tags().await?,
    })
}

/// The person's latest rating of each of these bourbons they rated, by bourbon id.
pub async fn latest(user: &User, product_ids: &[u64]) -> laravel::Result<HashMap<u64, String>> {
    let ratings = tastings::ratings(user, product_ids).await?.into_values();
    Ok(ratings
        .map(|rating| (rating.product_id, rating.latest.normalized().to_string()))
        .collect())
}

async fn flavor_tags() -> laravel::Result<Vec<FlavorTag>> {
    FlavorTag::query().order_by(FlavorTag::id).get().await
}

/// The tasting's release and flavors have to be loaded.
fn line(tasting: &Tasting) -> TastingLine {
    let mut flavor_tags: Vec<_> = tasting.flavor_tags.iter().cloned().collect();
    flavor_tags.sort_by_key(|tag| tag.id);

    TastingLine {
        id: tasting.id,
        version: tasting.updated_at,
        stars: tasting.stars.normalized().to_string(),
        tasted_on: tasting.tasted_on,
        release: tasting.release.as_ref().map(|release| TastedRelease {
            id: release.id,
            label: release.label.clone(),
        }),
        nose: tasting.nose.clone(),
        palate: tasting.palate.clone(),
        finish: tasting.finish.clone(),
        flavor_tags,
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct Shown {
    shown_newest: Option<u64>,
    shown_version: Option<Timestamp>,
}

pub async fn store(
    user: Authenticated<User>,
    Params(Id(product_id)): Params<Id>,
    request: Request,
) -> laravel::Result<Redirect> {
    let form: TastingForm = request.validate().await?;
    let shown: Shown = request.validate().await?;

    let rated = tastings::rate(&user, product_id, &form, shown.shown_newest.unwrap_or(0)).await?;

    let status = match rated {
        Rated::Saved { put_on_shelf: true } => "Rating saved. This bourbon is on your shelf as Tasted now.",
        Rated::Saved { put_on_shelf: false } => "Rating saved.",
        Rated::AlreadySaved => "You saved this rating already, so it wasn't added twice.",
        Rated::Merged => {
            let kept_id = kept_product::kept_id(product_id.cast_signed()).await?;
            let mut problems = InvalidInput::new();
            // An error, not a status: the page then keeps what was typed.
            problems.add(
                "form",
                "That bourbon was a duplicate, so your rating wasn't saved. This is the one we kept. Save again to \
                 rate this one.",
            );
            return Ok(redirect!(catalog::show, kept_id.unwrap_or_default()).with_errors(problems));
        }
    };
    Ok(redirect!(catalog::show, product_id).with("status", status))
}

pub async fn edit(user: Authenticated<User>, Params(Id(id)): Params<Id>) -> laravel::Result<Page> {
    let own = user.tastings().with((Tasting::release, Tasting::flavor_tags));
    let tasting = own.find_or_fail(id).await?;
    let mut product = Product::find_or_fail(tasting.product_id).await?;
    product.load_releases().await?;

    Ok(inertia::render(
        "Tastings/Edit",
        props! {
            product => json!({ "id": product.id, "name": product.name }),
            releases => catalog::release_lines(&product),
            tasting => line(&tasting),
            flavor_tags => flavor_tags().await?,
        },
    ))
}

pub async fn update(
    user: Authenticated<User>,
    Params(Id(id)): Params<Id>,
    request: Request,
) -> laravel::Result<Redirect> {
    let form: TastingForm = request.validate().await?;
    let shown: Shown = request.validate().await?;

    match tastings::change(&user, id, shown.shown_version, &form).await? {
        Some(tasting) => Ok(redirect!(catalog::show, tasting.product_id).with("status", "Tasting saved.")),
        None => {
            invalid!(form => "This tasting changed after you opened the page, so nothing was saved. What you entered is \
                              still here. Save again to replace the newer version.")
        }
    }
}

pub async fn destroy(
    user: Authenticated<User>,
    Params(Id(id)): Params<Id>,
    Valid(shown): Valid<Shown>,
) -> laravel::Result<Redirect> {
    // Back to the same page of the history.
    stay_put(match tastings::remove(&user, id, shown.shown_version).await? {
        Some(_) => "Tasting removed.",
        None => "This tasting changed after you opened the page, so it wasn't removed. This is how it looks now.",
    })
}

//! Opening and finishing a bottle, and taking that back. The buttons are on the bourbon's page and in the stash list, so
//! every answer goes back to where the tap was.

use laravel::inertia;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde_json::json;

use super::shelf::stay_put;
use crate::http::Id;
use crate::models::{Bottle, BottleStatus, User};
use crate::stash::bottles;

const CHANGED: &str = "That bottle changed after you opened the page, so nothing was changed. This is how it is now.";

#[laravel::input]
#[validate(authenticated)]
pub struct Move {
    #[validate(one_of([BottleStatus::Open, BottleStatus::Finished]))]
    status: BottleStatus,
    /// The status the page showed.
    shown: BottleStatus,
    /// The person's own day, which can be another one than the server's.
    #[validate(required.message("Enter a date."), invalid = "Enter a date.")]
    on: Option<Date>,
}

pub async fn update(
    user: Authenticated<User>,
    Params(Id(id)): Params<Id>,
    Valid(form): Valid<Move>,
) -> laravel::Result<Redirect> {
    let Some(on) = form.on else {
        laravel::validation::invalid!(on => "Enter a date.");
    };

    let moved = if form.status == BottleStatus::Open {
        bottles::open(&user, id, on).await?.map(|bottle| (bottle, false))
    } else {
        let finished = bottles::finish(&user, id, form.shown, on).await?;
        finished.map(|finished| (finished.bottle, finished.was_last))
    };
    let Some((bottle, was_last)) = moved else {
        return stay_put(CHANGED);
    };

    let status = match bottle.status {
        _ if was_last => {
            let bourbon = bottle.product().first_or_fail().await?.name;
            format!("Last bottle of {bourbon} finished. It's under Finished now.")
        }
        BottleStatus::Finished => format!("{} finished.", name(&bottle).await?),
        _ => format!("{} opened.", name(&bottle).await?),
    };
    inertia::flash("undo", json!({ "bottle": bottle.id, "shown": bottle.status }))?;
    stay_put(status)
}

#[laravel::input]
#[validate(authenticated)]
pub struct Shown {
    shown: BottleStatus,
}

/// Undo: one step back.
pub async fn destroy(
    user: Authenticated<User>,
    Params(Id(id)): Params<Id>,
    Valid(page): Valid<Shown>,
) -> laravel::Result<Redirect> {
    let status = match bottles::undo(&user, id, page.shown).await? {
        None => CHANGED.to_owned(),
        Some(bottle) if bottle.status == BottleStatus::Open => {
            format!("Undone. {} is open again.", name(&bottle).await?)
        }
        Some(bottle) => format!("Undone. {} is sealed again.", name(&bottle).await?),
    };
    stay_put(status)
}

/// With its release, to tell which one it was.
async fn name(bottle: &Bottle) -> laravel::Result<String> {
    let mut bottle = bottle.clone();
    bottle.load((Bottle::product, Bottle::release)).await?;
    Ok(match bottle.release.as_ref() {
        Some(release) => format!("{} ({})", bottle.product.name, release.label),
        None => bottle.product.name.clone(),
    })
}

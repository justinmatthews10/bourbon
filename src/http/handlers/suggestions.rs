use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::{Value, json};

use super::catalog;
use crate::catalog::entry_form::EntryForm;
use crate::catalog::label_rules::broken_rules;
use crate::catalog::search_text;
use crate::catalog::suggest::{self, MOST_WAITING, Outcome};
use crate::models::{Product, User};

#[laravel::query]
pub struct Prefill {
    /// What the person searched for.
    #[default]
    name: String,
}

pub async fn create(Query(prefill): Query<Prefill>) -> Page {
    inertia::render(
        "Suggestions/Create",
        props! { name => search_text::clean(&prefill.name) },
    )
}

#[laravel::input]
pub struct Answer {
    #[serde(default)]
    different_from: Vec<u64>,
}

pub async fn store(user: Authenticated<User>, request: Request) -> laravel::Result<Redirect> {
    // The review form's own struct, so its limits and messages hold here too. `suggest` reads only the five fields
    // that are on this page.
    let form: EntryForm = request.validate().await?;
    let mut problems = InvalidInput::new();
    for rule in broken_rules(&[], &form.proof, form.age_years, None) {
        problems.add(rule.field(), rule.to_string());
    }
    if !problems.is_empty() {
        return Err(problems.into());
    }
    let answer: Answer = request.parse()?;

    Ok(match suggest::suggest(&user, &form, &answer.different_from).await? {
        Outcome::Sent(product) => redirect!(catalog::show, product.id).with(
            "status",
            format!(
                "“{}” is sent for review. Only you can see it until it's approved.",
                product.name
            ),
        ),
        Outcome::AlreadySent(product) => redirect!(catalog::show, product.id).with(
            "status",
            "You already sent this one, so nothing new was added. Only you can see it until it's approved.",
        ),
        Outcome::LooksLike(matches) => {
            inertia::flash("matches", matches.iter().map(summary).collect::<Vec<_>>())?;
            Redirect::back()
        }
        Outcome::TooManyWaiting => Redirect::back().with(
            "status",
            format!(
                "You have {MOST_WAITING} bourbons waiting for review, the most at one time. This one wasn't sent. \
                 Try again when one has been checked."
            ),
        ),
    })
}

fn summary(product: &Product) -> Value {
    json!({
        "id": product.id,
        "name": product.name,
        "brand": product.brand,
        "proof": product.proof.normalized(),
        "age_years": product.age_years,
    })
}

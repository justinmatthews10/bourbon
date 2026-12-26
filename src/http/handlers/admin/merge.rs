use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde_json::json;

use super::catalog;
use crate::catalog::merge::{self, Outcome, Plan};
use crate::catalog::search_text;
use crate::models::{Product, ProductStatus, Release};

const MOST_RESULTS: u64 = 20;

#[laravel::query]
pub struct Search {
    q: Option<String>,
}

/// Choosing the entry to keep: the likely duplicates, or a search.
pub async fn create(product: Product, Query(search): Query<Search>) -> laravel::Result<Response> {
    if product.status == ProductStatus::Merged {
        return Ok(redirect!(catalog::show, &product).into_response());
    }

    let text = search_text::clean(&search.q.unwrap_or_default());
    let found = if text.is_empty() {
        let aliases = product.aliases().get().await?;
        let aliases: Vec<_> = aliases.into_iter().map(|alias| alias.name).collect();
        Product::duplicates_of(&product.brand, &product.name, &aliases)
    } else {
        Product::matching(Product::query(), &text)
    };
    let found = found
        .filter(Product::status.eq(ProductStatus::Approved))
        .filter(Product::id.ne(product.id))
        .limit(MOST_RESULTS)
        .get()
        .await?;

    Ok(inertia::render(
        "Admin/Catalog/Merge",
        props! {
            entry => catalog::summary(&product),
            q => text,
            found => found.iter().map(catalog::summary).collect::<Vec<_>>(),
            most_results => MOST_RESULTS,
        },
    )
    .into_response())
}

/// Shows both entries and what will happen, before anything does.
pub async fn show(product: Product, request: Request) -> laravel::Result<Response> {
    let kept: Product = request.model("kept").await?;
    if !merge::is_possible(&product, &kept) {
        return Ok(redirect!(create, &product)
            .with("status", "That entry can't be the one to keep. Choose an approved one.")
            .into_response());
    }
    let plan = merge::plan(&product, &kept).await?;

    Ok(page(&product, &kept, &plan).into_response())
}

fn page(product: &Product, kept: &Product, plan: &Plan) -> Page {
    let label = |release: &Release| json!({ "id": release.id, "kind": release.kind, "label": release.label });
    let moved: Vec<_> = plan.moved_releases.iter().map(|moved| label(&moved.release)).collect();
    // With the proof and availability that are lost for good, its bourbon's included.
    let dropped: Vec<_> = plan
        .dropped_releases
        .iter()
        .map(|release| {
            let mut lost = catalog::release(release);
            lost["proof"] = json!(release.proof.as_ref().unwrap_or(&product.proof).normalized());
            lost["availability"] = json!(release.availability.or(product.availability));
            lost
        })
        .collect();

    inertia::render(
        "Admin/Catalog/ConfirmMerge",
        props! {
            entry => catalog::summary(product),
            kept => catalog::summary(kept),
            new_aliases => plan.new_aliases.clone(),
            moved_releases => moved,
            dropped_releases => dropped,
            people => plan.people,
            problems => plan.problems.clone(),
        },
    )
}

#[laravel::input]
#[validate(authenticated)]
pub struct Versions {
    shown_version: Option<Timestamp>,
    shown_kept_version: Option<Timestamp>,
}

pub async fn store(product: Product, request: Request) -> laravel::Result<Redirect> {
    let kept: Product = request.model("kept").await?;
    let shown: Versions = request.validate().await?;

    let outcome = merge::merge((product.id, shown.shown_version), (kept.id, shown.shown_kept_version)).await?;

    Ok(match outcome {
        Outcome::Merged => redirect!(catalog::show, &kept)
            .with("status", format!("“{}” is merged into “{}”.", product.name, kept.name)),
        Outcome::Changed => redirect!(catalog::show, &product).with(
            "status",
            "One of the two entries changed after you opened the page, so nothing was merged.",
        ),
        // The page lists the problems.
        Outcome::Blocked => redirect!(show, &product, &kept),
    })
}

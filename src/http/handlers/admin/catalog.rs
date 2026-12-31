use laravel::db;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::catalog::draft_file::is_web_address;
use crate::catalog::entry_form::EntryForm;
use crate::catalog::review;
use crate::models::{Product, ProductAlias, ProductStatus, Release, Submission};
use crate::stash::amount_as_typed;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Tab {
    #[default]
    Waiting,
    Approved,
    Rejected,
}

#[laravel::query]
#[derive(Serialize)]
pub struct Shown {
    #[default]
    tab: Tab,
}

pub async fn index(Query(shown): Query<Shown>) -> laravel::Result<Response> {
    let status = match shown.tab {
        Tab::Waiting => ProductStatus::Draft,
        Tab::Approved => ProductStatus::Approved,
        Tab::Rejected => ProductStatus::Rejected,
    };
    let entries = Product::query()
        .filter(Product::status.eq(status))
        .with(Product::submission.with(Submission::submitter));
    let entries = match shown.tab {
        Tab::Waiting => entries.order_by(Product::created_at),
        Tab::Approved => entries.order_by(Product::name),
        Tab::Rejected => entries.order_by(Product::updated_at.desc()),
    };
    let entries = entries.order_by(Product::id).paginate(20).await?.appends(&shown);

    // Approving the only entry on the last page leaves that page empty.
    if entries.current_page() > entries.last_page() {
        return Ok(Redirect::to(entries.url(entries.last_page())).into_response());
    }

    let entries = entries.map(
        |product| json!({ "id": product.id, "name": product.name, "brand": product.brand, "origin": origin(&product) }),
    );
    Ok(inertia::render("Admin/Catalog/Index", props! { tab => shown.tab, entries }).into_response())
}

/// Who or what an entry came from. Needs the submission and its submitter loaded.
fn origin(product: &Product) -> Value {
    let Some(submission) = product.submission.as_ref() else {
        return json!({ "kind": "unknown" });
    };
    match (submission.submitter.as_ref(), &submission.draft_file) {
        (Some(person), _) => json!({ "kind": "person", "name": person.name }),
        (None, Some(file)) => json!({ "kind": "draft_file", "name": file }),
        (None, None) => json!({ "kind": "deleted_account" }),
    }
}

pub async fn show(mut product: Product, session: Session) -> laravel::Result<Response> {
    if let Some(kept) = product.merged_into_id {
        // The message can be from an action that was refused because of the merge.
        let status = session
            .get::<String>("status")
            .unwrap_or_else(|| format!("“{}” was merged into this entry.", product.name));
        return Ok(redirect!(show, kept).with("status", status).into_response());
    }

    product
        .load((
            Product::aliases.query(|aliases| aliases.order_by(ProductAlias::id)),
            Product::releases.query(|releases| releases.order_by(Release::id)),
            Product::submission.with(Submission::submitter),
        ))
        .await?;
    let aliases: Vec<_> = product.aliases.iter().map(|alias| alias.name.clone()).collect();
    let duplicates = Product::duplicates_of(&product.brand, &product.name, &aliases)
        .filter(Product::id.ne(product.id))
        .get()
        .await?;
    let submission = product.submission.as_ref();
    let used_releases = product
        .releases()
        .filter(Release::is_in_use())
        .pluck(Release::id)
        .await?;

    Ok(inertia::render(
        "Admin/Catalog/Show",
        props! {
            entry => entry(&product, &aliases, &used_releases),
            origin => origin(&product),
            proposed => submission.map(|submission| submission.proposed.clone()),
            sources => submission.map(sources).unwrap_or_default(),
            rejection_reason => submission.and_then(|submission| submission.rejection_reason.clone()),
            duplicates => duplicates.iter().map(summary).collect::<Vec<_>>(),
        },
    )
    .into_response())
}

fn entry(product: &Product, aliases: &[String], used_releases: &[u64]) -> Value {
    let releases: Vec<_> = product
        .releases
        .iter()
        .map(|item| {
            let mut fields = release(item);
            fields["in_use"] = json!(used_releases.contains(&item.id));
            fields
        })
        .collect();

    json!({
        "id": product.id,
        "version": product.updated_at,
        "status": product.status,
        "name": product.name,
        "brand": product.brand,
        "distillery_name": product.distillery_name,
        "styles": product.styles,
        "proof": product.proof.normalized(),
        "age_years": product.age_years,
        "corn_percent": product.corn_percent,
        "rye_percent": product.rye_percent,
        "wheat_percent": product.wheat_percent,
        "barley_percent": product.barley_percent,
        "price_range": product.price_range,
        "store_price": product.store_price.as_ref().map(ToString::to_string),
        "store_price_on": product.store_price_on,
        "availability": product.availability,
        "description": product.description,
        "aliases": aliases,
        "releases": releases,
    })
}

pub fn release(release: &Release) -> Value {
    json!({
        "id": release.id,
        "kind": release.kind,
        "label": release.label,
        "proof": release.proof.as_ref().map(|proof| proof.normalized()),
        "availability": release.availability,
    })
}

/// Enough to tell two bourbons apart.
pub fn summary(product: &Product) -> Value {
    json!({
        "id": product.id,
        "version": product.updated_at,
        "status": product.status,
        "name": product.name,
        "brand": product.brand,
        "distillery_name": product.distillery_name,
        "proof": product.proof.normalized(),
        "age_years": product.age_years,
    })
}

/// People can type anything as a source, so only web addresses become links.
fn sources(submission: &Submission) -> Vec<Value> {
    submission
        .sources
        .iter()
        .map(|source| json!({ "text": source, "is_link": is_web_address(source) }))
        .collect()
}

#[laravel::input]
pub struct Submitted {
    shown_version: Option<Timestamp>,
    /// Set by the Approve button. The Save button leaves it out.
    #[serde(default)]
    approve: bool,
}

pub async fn update(product: Product, mut request: Request) -> laravel::Result<Redirect> {
    request.transform_input(|form| amount_as_typed(form, "store_price"));
    let submitted: Submitted = request.parse()?;

    let saved = db::transaction(async |_| {
        // Checked before the fields: a message about one would show up next to values nobody typed.
        let Some(entry) = review::unchanged(product.id, submitted.shown_version).await? else {
            return Ok(None);
        };
        let form: EntryForm = request.validate().await?;
        review::save(entry, &form, submitted.approve).await?;
        Ok(Some(form.name))
    })
    .await;

    let saved = match saved {
        Err(error) if review::is_name_taken(&error) => {
            invalid!(name => "The catalog already has an approved whiskey with this brand and name. Merge the two, or change the name.");
        }
        saved => saved?,
    };

    Ok(match saved {
        None => redirect!(show, &product).with(
            "status",
            "This entry changed after you opened it, so nothing was saved. This is how it looks now.",
        ),
        Some(name) if submitted.approve => {
            redirect!(index).with("status", format!("“{name}” is approved. Everyone can see it now."))
        }
        Some(_) => redirect!(show, &product).with("status", "Your changes are saved."),
    })
}

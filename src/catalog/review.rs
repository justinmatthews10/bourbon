//! What an admin can do to a catalog entry on its own. Merging two is in `merge`.
//!
//! An entry's `updated_at` is its version: every change here sets it, also when only its other names or its releases
//! changed. A page sends back the one it showed, so a form left open in another tab can't undo newer work.

use laravel::db;
use laravel::model::{create, update};
use laravel::time::{Timestamp, today};

use crate::catalog::entry_form::{EntryForm, ReleaseForm};
use crate::models::{Product, ProductStatus, Release, Submission};

/// The entry as the page showed it, or `None` if it changed since. Call it inside a transaction: it keeps everyone
/// else from changing the entry until the end.
pub async fn unchanged(id: u64, shown_version: Option<Timestamp>) -> laravel::Result<Option<Product>> {
    let product = Product::query()
        .filter(Product::id.eq(id))
        .filter(Product::status.ne(ProductStatus::Merged))
        .lock_for_update()
        .first()
        .await?;

    Ok(product.filter(|product| shown_version == Some(product.updated_at)))
}

/// Saves the whole form, and approves the entry if asked. Fails with a message per field when the form breaks a rule.
/// Call it inside a transaction.
pub async fn save(mut product: Product, form: &EntryForm, approve: bool) -> laravel::Result<()> {
    let status = if approve {
        ProductStatus::Approved
    } else {
        product.status
    };
    let mut problems = form.problems(status == ProductStatus::Approved);
    for label in used_but_removed(&product, form).await? {
        problems.add(
            "releases",
            format!(
                "Someone has “{label}” in their stash now, so it can't be removed. Open this page again to get it back."
            ),
        );
    }
    if !problems.is_empty() {
        return Err(problems.into());
    }

    if form.store_price != product.store_price {
        update!(product {
            store_price: form.store_price.clone(),
            store_price_on: form.store_price.as_ref().map(|_| today()),
            store_price_edited_at: laravel::now(),
        })
        .await?;
    }
    update!(product {
        name: &form.name,
        brand: &form.brand,
        distillery_name: &form.distillery_name,
        styles: &form.styles,
        proof: &form.proof,
        age_years: form.age_years,
        corn_percent: form.corn_percent,
        rye_percent: form.rye_percent,
        wheat_percent: form.wheat_percent,
        barley_percent: form.barley_percent,
        price_range: form.price_range,
        availability: form.availability,
        description: form.description.as_deref(),
        status: status,
        updated_at: laravel::now(),
    })
    .await?;

    if status == ProductStatus::Approved {
        set_rejection_reason(&product, None).await?;
    }
    save_aliases(&product, &form.alias_names()).await?;
    save_releases(&product, &form.releases).await
}

/// Labels of the releases that are gone from the form while someone's bottle or tasting points at them.
async fn used_but_removed(product: &Product, form: &EntryForm) -> laravel::Result<Vec<String>> {
    let sent: Vec<_> = form.releases.iter().filter_map(|release| release.id).collect();
    let removed = product.releases().filter(Release::id.is_not_in(sent));
    let used = removed.filter(Release::is_in_use()).order_by(Release::id);
    used.pluck(Release::label).await
}

/// Whether saving failed because another approved bourbon has this brand and name.
pub fn is_name_taken(error: &laravel::Error) -> bool {
    error.to_string().contains("products_approved_name_unique")
}

/// Turns down a suggestion, or changes the reason given for one already turned down. Returns whether it did: people
/// may have an approved bourbon on their shelf, so that one can't be taken away again.
pub async fn reject(mut product: Product, reason: Option<&str>) -> laravel::Result<bool> {
    if product.status == ProductStatus::Approved {
        return Ok(false);
    }
    update!(product {
        status: ProductStatus::Rejected,
        updated_at: laravel::now()
    })
    .await?;
    set_rejection_reason(&product, reason).await?;
    Ok(true)
}

async fn set_rejection_reason(product: &Product, reason: Option<&str>) -> laravel::Result<()> {
    update!(Submission::query().filter(Submission::product_id.eq(product.id)) { rejection_reason: reason }).await?;
    mark_handled(product).await
}

/// Notes that an admin worked on the entry, so `catalog:approve` leaves it alone from now on.
pub async fn mark_handled(product: &Product) -> laravel::Result<()> {
    let submission = Submission::query().filter(Submission::product_id.eq(product.id));
    update!(submission {
        updated_at: laravel::now()
    })
    .await?;
    Ok(())
}

async fn save_aliases(product: &Product, names: &[&str]) -> laravel::Result<()> {
    let mut kept = Vec::new();
    for alias in product.aliases().get().await? {
        if names.contains(&alias.name.as_str()) {
            kept.push(alias.name);
        } else {
            alias.delete().await?;
        }
    }
    for name in names.iter().filter(|name| !kept.iter().any(|kept| kept == *name)) {
        add_alias(product, name).await?;
    }
    Ok(())
}

/// Two names that search treats as one, such as "W.L." and "WL", are kept once.
pub async fn add_alias(product: &Product, name: &str) -> laravel::Result<()> {
    let product_id = product.id;
    db::query!(
        "insert into product_aliases (product_id, name, created_at, updated_at)
        values ({product_id}, {name}, now(), now())
        on conflict (product_id, name_key) do nothing"
    )
    .insert()
    .await?;
    Ok(())
}

/// Changes releases in place, because people's bottles will point at them.
async fn save_releases(product: &Product, forms: &[ReleaseForm]) -> laravel::Result<()> {
    let mut stored = product.releases().get().await?;
    let mut changed = Vec::new();
    for form in forms {
        let Some(id) = form.id else { continue };
        let Some(index) = stored.iter().position(|release| release.id == id) else {
            return Err(laravel::abort(404));
        };
        changed.push((stored.swap_remove(index), form));
    }
    for removed in stored {
        removed.delete().await?;
    }

    // Two releases can swap labels, and the database refuses even a moment with the same one twice.
    for (release, form) in &mut changed {
        if release.label != form.label || release.kind != form.kind {
            update!(release {
                label: format!("(renaming {})", release.id)
            })
            .await?;
        }
    }
    for (mut release, form) in changed {
        update!(release {
            kind: form.kind,
            label: &form.label,
            proof: form.proof.clone(),
            availability: form.availability,
        })
        .await?;
    }
    for form in forms.iter().filter(|form| form.id.is_none()) {
        create!(Release {
            product: product,
            kind: form.kind,
            label: &form.label,
            proof: form.proof.clone(),
            availability: form.availability,
        })
        .await?;
    }
    Ok(())
}

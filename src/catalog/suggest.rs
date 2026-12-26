//! Adding a bourbon someone couldn't find. It waits for review, and until then only they see it.

use laravel::db::{self, Builder};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::json;

use crate::catalog::entry_form::EntryForm;
use crate::catalog::label_rules::broken_rules;
use crate::models::{Product, ProductStatus, Submission, User};

/// How many suggestions one person can have waiting, so nobody can flood the review queue.
pub const MOST_WAITING: u64 = 20;

pub enum Outcome {
    Sent(Product),
    /// The same brand and name from this person already waits.
    AlreadySent(Product),
    /// Ones this person can see that look the same, and that they haven't said theirs differs from.
    LooksLike(Vec<Product>),
    TooManyWaiting,
}

/// `different_from` holds the matches the page showed when the person said theirs is a different one. Fails with a
/// message per field when the form breaks a label rule.
pub async fn suggest(sender: &User, form: &EntryForm, different_from: &[u64]) -> laravel::Result<Outcome> {
    let mut problems = InvalidInput::new();
    for rule in broken_rules(&[], &form.proof, form.age_years, None) {
        problems.add(rule.field(), rule.to_string());
    }
    if !problems.is_empty() {
        return Err(problems.into());
    }

    db::transaction(async |_| {
        // Locked, so two sends at the same moment take turns and the second one sees the first.
        User::query()
            .filter(User::id.eq(sender.id))
            .lock_for_update()
            .first_or_fail()
            .await?;

        if let Some(product) = already_sent(sender, form).await? {
            return Ok(Outcome::AlreadySent(product));
        }

        // A match this person can't see isn't mentioned: it would give away someone else's suggestion.
        let matches = Product::duplicates_of(&form.brand, &form.name, &[])
            .filter(Product::visible_to(sender))
            .get()
            .await?;
        if matches.iter().any(|product| !different_from.contains(&product.id)) {
            return Ok(Outcome::LooksLike(matches));
        }

        if waiting_from(sender).count().await? >= MOST_WAITING {
            return Ok(Outcome::TooManyWaiting);
        }

        save(sender, form).await.map(Outcome::Sent)
    })
    .await
}

fn waiting_from(sender: &User) -> Builder<Product> {
    Product::query()
        .filter(Product::status.eq(ProductStatus::Draft))
        .filter(Product::submission.exists_where(Submission::submitter_id.eq(sender.id)))
}

async fn already_sent(sender: &User, form: &EntryForm) -> laravel::Result<Option<Product>> {
    let (brand, name) = (&form.brand, &form.name);
    waiting_from(sender)
        .filter(db::raw!(
            "products.brand_key = search_key({brand}::text) and products.name_key = search_key({name}::text)"
        ))
        .first()
        .await
}

/// Everything else on the entry is for the admin to fill in.
async fn save(sender: &User, form: &EntryForm) -> laravel::Result<Product> {
    let product = create!(Product {
        name: &form.name,
        brand: &form.brand,
        distillery_name: &form.distillery_name,
        proof: &form.proof,
        age_years: form.age_years,
    })
    .await?;
    let age = form
        .age_years
        .map_or_else(|| json!("no age statement"), |age| json!(age));
    create!(Submission {
        product: &product,
        submitter: sender,
        proposed: json!({
            "name": form.name,
            "brand": form.brand,
            "distillery": form.distillery_name,
            "proof": form.proof.normalized().to_string(),
            "age": age,
        }),
    })
    .await?;
    Ok(product)
}

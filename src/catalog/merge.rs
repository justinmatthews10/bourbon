//! Merging a bourbon into another entry for the same one. It can't be undone.

use laravel::db;
use laravel::model::update;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::catalog::label_rules::broken_rules;
use crate::catalog::review;
use crate::models::{Availability, Product, ProductStatus, Release};
use crate::stash;

/// What a merge will do, to show before it happens.
pub struct Plan {
    pub new_aliases: Vec<String>,
    pub moved_releases: Vec<Move>,
    /// The kept entry already has these.
    pub dropped_releases: Vec<Release>,
    /// How many people have the merged entry on their shelf. For them it becomes the kept one.
    pub people: u64,
    /// Reasons it can't go ahead. Usually empty.
    pub problems: Vec<String>,
}

pub struct Move {
    pub release: Release,
    /// Its proof and availability once it's moved.
    pub proof: Option<Decimal>,
    pub availability: Option<Availability>,
}

pub enum Outcome {
    Merged,
    /// One of the two isn't how the page showed it.
    Changed,
    /// The plan has problems.
    Blocked,
}

pub fn is_possible(from: &Product, kept: &Product) -> bool {
    from.id != kept.id && from.status != ProductStatus::Merged && kept.status == ProductStatus::Approved
}

pub async fn plan(from: &Product, kept: &Product) -> laravel::Result<Plan> {
    let kept_id = kept.id;
    let same_release = db::raw!(
        "exists (
            select 1 from releases as others
            where others.product_id = {kept_id} and others.kind = releases.kind
                and lower(others.label) = lower(releases.label)
        )"
    );
    let dropped_releases = from.releases().filter(same_release).order_by(Release::id).get().await?;
    let releases = from.releases().order_by(Release::id).get().await?;
    let moved_releases: Vec<_> = releases
        .into_iter()
        .filter(|release| dropped_releases.iter().all(|dropped| dropped.id != release.id))
        .map(|release| Move {
            // None of its own means "the bourbon's", which must not change along with the bourbon.
            proof: match &release.proof {
                None if from.proof != kept.proof => Some(from.proof.clone()),
                proof => proof.clone(),
            },
            availability: match release.availability {
                None if from.availability != kept.availability => from.availability,
                availability => availability,
            },
            release,
        })
        .collect();

    let mut problems = Vec::new();
    for Move { release, proof, .. } in &moved_releases {
        let Some(proof) = proof else { continue };
        for rule in broken_rules(&kept.styles, proof, None, None) {
            problems.push(format!("{} is {} proof. {rule}", release.label, proof.normalized()));
        }
    }

    Ok(Plan {
        new_aliases: new_aliases(from, kept).await?,
        moved_releases,
        dropped_releases,
        people: stash::merge::people_with(from).await?,
        problems,
    })
}

/// The merged entry's name and other names, without those the kept entry has already.
async fn new_aliases(from: &Product, kept: &Product) -> laravel::Result<Vec<String>> {
    let (from_id, kept_id) = (from.id, kept.id);
    db::query!(
        "select distinct on (name_key) name from (
            select name, name_key, 0 as place from products where id = {from_id}
            union all
            select name, name_key, 1 from product_aliases where product_id = {from_id}
        ) as names
        where name_key not in (
            select name_key from products where id = {kept_id}
            union all
            select name_key from product_aliases where product_id = {kept_id}
        )
        order by name_key, place"
    )
    .select_as()
    .await
}

pub async fn merge(from: (u64, Option<Timestamp>), kept: (u64, Option<Timestamp>)) -> laravel::Result<Outcome> {
    // It touches many people's shelves, so it can meet an account deletion halfway. Then one of the two starts over.
    db::transaction_with_attempts(3, async |_| {
        // Both at once and always in the same order, so two merges can't wait for each other forever.
        Product::query()
            .filter(Product::id.is_in([from.0, kept.0]))
            .order_by(Product::id)
            .lock_for_update()
            .get()
            .await?;
        let from = review::unchanged(from.0, from.1).await?;
        let kept = review::unchanged(kept.0, kept.1).await?;
        let (Some(from), Some(kept)) = (from, kept) else {
            return Ok(Outcome::Changed);
        };
        if !is_possible(&from, &kept) {
            return Ok(Outcome::Changed);
        }
        let plan = plan(&from, &kept).await?;
        if !plan.problems.is_empty() {
            return Ok(Outcome::Blocked);
        }
        carry_out(plan, from, kept).await?;
        Ok(Outcome::Merged)
    })
    .await
}

async fn carry_out(plan: Plan, mut from: Product, mut kept: Product) -> laravel::Result<()> {
    from.aliases().delete().await?;
    for name in &plan.new_aliases {
        review::add_alias(&kept, name).await?;
    }
    for Move {
        mut release,
        proof,
        availability,
    } in plan.moved_releases
    {
        update!(release {
            product: &kept,
            proof: proof,
            availability: availability
        })
        .await?;
    }
    stash::merge::move_to_kept(&from, &kept).await?;
    from.releases().delete().await?;

    // Entries merged into this one earlier follow along, so an old link needs one step, not a chain.
    update!(Product::query().filter(Product::merged_into_id.eq(from.id)) { merged_into: &kept }).await?;
    update!(from {
        status: ProductStatus::Merged,
        merged_into: &kept,
        updated_at: laravel::now()
    })
    .await?;
    review::mark_handled(&kept).await?;
    if kept.store_price.is_none() {
        update!(kept {
            store_price: from.store_price,
            store_price_on: from.store_price_on,
            // Whatever an admin decided about either one, catalog:prices leaves alone.
            store_price_edited_at: kept.store_price_edited_at.or(from.store_price_edited_at),
        })
        .await?;
    }
    update!(kept {
        updated_at: laravel::now()
    })
    .await
}

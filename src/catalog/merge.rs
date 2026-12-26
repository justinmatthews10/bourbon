//! Merging a bourbon into another entry for the same one. It can't be undone.

use laravel::db;
use laravel::model::update;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::catalog::label_rules::broken_rules;
use crate::catalog::review;
use crate::models::{Product, ProductStatus, Release};

/// What a merge will do, to show before it happens.
pub struct Plan {
    pub new_aliases: Vec<String>,
    pub moved_releases: Vec<Move>,
    /// The kept entry already has these.
    pub dropped_releases: Vec<Release>,
    /// Reasons it can't go ahead. Usually empty.
    pub problems: Vec<String>,
}

pub struct Move {
    pub release: Release,
    /// Its proof once it's moved.
    pub proof: Option<Decimal>,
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
            // No proof of its own means "the bourbon's proof", which must not change along with the bourbon.
            proof: match &release.proof {
                None if from.proof != kept.proof => Some(from.proof.clone()),
                proof => proof.clone(),
            },
            release,
        })
        .collect();

    let mut problems = Vec::new();
    for Move { release, proof } in &moved_releases {
        let Some(proof) = proof else { continue };
        for rule in broken_rules(&kept.styles, proof, None, None) {
            problems.push(format!("{} is {} proof. {rule}", release.label, proof.normalized()));
        }
    }

    Ok(Plan {
        new_aliases: new_aliases(from, kept).await?,
        moved_releases,
        dropped_releases,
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
    db::transaction(async |_| {
        // Always in the same order, so two merges at once can't wait for each other forever.
        let (from, kept) = if from.0 < kept.0 {
            let first = review::unchanged(from.0, from.1).await?;
            (first, review::unchanged(kept.0, kept.1).await?)
        } else {
            let first = review::unchanged(kept.0, kept.1).await?;
            (review::unchanged(from.0, from.1).await?, first)
        };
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
    // Phase 4: move shelf entries (someone who has both keeps the stronger state), bottles and tastings here, before
    // any release goes. Those on a dropped release move to the kept entry's release with the same label.

    from.aliases().delete().await?;
    for name in &plan.new_aliases {
        review::add_alias(&kept, name).await?;
    }
    for Move { mut release, proof } in plan.moved_releases {
        update!(release {
            product: &kept,
            proof: proof
        })
        .await?;
    }
    from.releases().delete().await?;

    // Entries merged into this one earlier follow along, so an old link needs one step, not a chain.
    update!(Product::query().filter(Product::merged_into_id.eq(from.id)) { merged_into: &kept }).await?;
    update!(from {
        status: ProductStatus::Merged,
        merged_into: &kept,
        updated_at: laravel::now()
    })
    .await?;
    update!(kept {
        updated_at: laravel::now()
    })
    .await
}

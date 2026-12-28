use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use laravel::console::{Console, command};
use laravel::db;
use laravel::model::update;

use crate::catalog::label_rules::broken_rules;
use crate::catalog::review;
use crate::models::{Availability, Product, ProductStatus, Release, Submission};

enum Outcome {
    Approved,
    /// Approved from the list earlier, and the list says something else now.
    Changed,
    /// Someone approved, changed, rejected or merged it since the import. Their decision stands.
    Decided,
    Refused(String),
}

/// Approve imported bourbons that the owner already said yes to, each with its availability. A changed availability on
/// the list also reaches bourbons approved from it earlier, unless an admin has worked on them since.
#[command("catalog:approve")]
pub async fn catalog_approve(
    /// The list: the name of each draft file, and the availability it was approved with.
    #[arg(default_value = "data/seed/catalog-approved.json")]
    list: PathBuf,
    console: &mut Console,
) -> laravel::Result<u8> {
    let read = fs::read_to_string(&list).map_err(|error| error.to_string());
    let entries: BTreeMap<String, Availability> =
        match read.and_then(|json| serde_json::from_str(&json).map_err(|error| error.to_string())) {
            Ok(entries) => entries,
            Err(error) => {
                console.error(format!("Can't read the list {}: {error}.", list.display()));
                return Ok(1);
            }
        };

    let (mut approved, mut changed, mut decided, mut refused) = (0, 0, 0, 0);
    for (file, availability) in entries {
        match approve(&file, availability).await {
            Ok(Outcome::Approved) => approved += 1,
            Ok(Outcome::Changed) => changed += 1,
            Ok(Outcome::Decided) => decided += 1,
            Ok(Outcome::Refused(problem)) => {
                refused += 1;
                console.error(format!("{file}: {problem}"));
            }
            Err(error) if review::is_name_taken(&error) => {
                refused += 1;
                console.error(format!(
                    "{file}: The catalog already has a whiskey with this brand and name."
                ));
            }
            Err(error) => return Err(error),
        }
    }

    console.line(format!(
        "Approved {approved}. Availability changed: {changed}. Already decided: {decided}. With problems: {refused}."
    ));
    Ok(u8::from(refused > 0))
}

async fn approve(file: &str, availability: Availability) -> laravel::Result<Outcome> {
    db::transaction(async |_| {
        let Some(submission) = Submission::first_where(Submission::draft_file.eq(file)).await? else {
            return Ok(Outcome::Refused(
                "Not imported yet. Run catalog:import first.".to_owned(),
            ));
        };
        let mut product = Product::query()
            .lock_for_update()
            .find_or_fail(submission.product_id)
            .await?;
        let handled = submission.updated_at != submission.created_at;
        if product.status == ProductStatus::Approved && !handled && product.availability != Some(availability) {
            update!(product {
                availability: availability,
                updated_at: laravel::now(),
            })
            .await?;
            return Ok(Outcome::Changed);
        }
        if product.status != ProductStatus::Draft || product.updated_at != product.created_at {
            return Ok(Outcome::Decided);
        }

        let releases = product.releases().order_by(Release::id).get().await?;
        let proofs = releases.iter().filter_map(|release| release.proof.as_ref());
        for proof in proofs.chain([&product.proof]) {
            let broken = broken_rules(&product.styles, proof, product.age_years, product.corn_percent);
            if let Some(rule) = broken.first() {
                return Ok(Outcome::Refused(rule.to_string()));
            }
        }

        update!(product {
            status: ProductStatus::Approved,
            availability: availability,
            updated_at: laravel::now(),
        })
        .await?;
        Ok(Outcome::Approved)
    })
    .await
}

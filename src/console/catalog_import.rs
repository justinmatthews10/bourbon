use std::fs;
use std::path::{Path, PathBuf};

use laravel::console::{Console, command};
use laravel::db;
use laravel::model::create;

use crate::catalog::draft_file::DraftFile;
use crate::models::{Product, ProductAlias, ProductStatus, Release, Submission};

enum Outcome {
    Imported,
    AlreadyImported,
    /// The file was edited after its import. The admin may have edited the entry too, so it's left alone.
    ChangedSince,
    Refused(Vec<String>),
}

/// Import drafted bourbons, one JSON file each, for an admin to review.
#[command("catalog:import")]
pub async fn catalog_import(
    /// The folder with the draft files.
    #[arg(default_value = "data/seed/catalog-drafts")]
    folder: PathBuf,
    console: &mut Console,
) -> laravel::Result<u8> {
    let files = match draft_files(&folder) {
        Ok(files) => files,
        Err(error) => {
            console.error(format!("Can't read the folder {}: {error}.", folder.display()));
            return Ok(1);
        }
    };

    let (mut imported, mut already, mut refused) = (0, 0, 0);
    for (name, path) in files {
        match import(&name, &path).await? {
            Outcome::Imported => imported += 1,
            Outcome::AlreadyImported => already += 1,
            Outcome::ChangedSince => {
                already += 1;
                console.warn(format!(
                    "{name}: This file changed after it was imported. Make the change in the entry itself."
                ));
            }
            Outcome::Refused(problems) => {
                refused += 1;
                for problem in problems {
                    console.error(format!("{name}: {problem}"));
                }
            }
        }
    }

    console.line(format!(
        "Imported {imported} as drafts. Already there: {already}. With problems: {refused}."
    ));
    Ok(u8::from(refused > 0))
}

/// Every file except the README and hidden ones, in name order, so a misnamed draft is reported and not skipped.
fn draft_files(folder: &Path) -> std::io::Result<Vec<(String, PathBuf)>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name != "README.md" && !name.starts_with('.') {
            files.push((name, entry.path()));
        }
    }
    files.sort();
    Ok(files)
}

async fn import(file: &str, path: &Path) -> laravel::Result<Outcome> {
    let refused = |problem: String| Ok(Outcome::Refused(vec![problem]));

    if path.extension().is_none_or(|extension| extension != "json") {
        return refused("Only .json files belong in this folder.".to_owned());
    }
    let json = match fs::read_to_string(path) {
        Ok(json) => json,
        Err(error) => return refused(format!("Can't read this file: {error}.")),
    };
    let draft = match DraftFile::parse(&json) {
        Ok(draft) => draft,
        Err(problems) => return Ok(Outcome::Refused(problems)),
    };

    if let Some(submission) = Submission::first_where(Submission::draft_file.eq(file)).await? {
        return Ok(if submission.proposed == draft.content {
            Outcome::AlreadyImported
        } else {
            Outcome::ChangedSince
        });
    }
    if let Some(product) = Product::duplicates_of(&draft.brand, &draft.name, &draft.aliases)
        .first()
        .await?
    {
        return refused(format!(
            "This looks like {} by {} (number {}), which is already in the catalog or waiting for review.",
            product.name, product.brand, product.id
        ));
    }

    match store(file, &draft).await {
        Ok(()) => Ok(Outcome::Imported),
        // Only the database knows which names count as the same, such as "W.L." and "WL".
        Err(error) if db::is_unique_violation(&error) => {
            refused("Two of its aliases, or two of its releases, are the same.".to_owned())
        }
        Err(error) => Err(error),
    }
}

async fn store(file: &str, draft: &DraftFile) -> laravel::Result<()> {
    db::transaction(async |_| {
        let product = create!(Product {
            name: &draft.name,
            brand: &draft.brand,
            distillery_name: &draft.distillery,
            styles: &draft.styles,
            proof: &draft.proof,
            age_years: draft.age_years,
            corn_percent: draft.mashbill.map(|mashbill| mashbill.corn),
            rye_percent: draft.mashbill.map(|mashbill| mashbill.rye),
            wheat_percent: draft.mashbill.map(|mashbill| mashbill.wheat),
            barley_percent: draft.mashbill.map(|mashbill| mashbill.barley),
            price_range: draft.price_range,
            description: &draft.description,
            status: ProductStatus::Draft,
        })
        .await?;

        for alias in &draft.aliases {
            create!(ProductAlias {
                product: &product,
                name: alias
            })
            .await?;
        }
        for release in &draft.releases {
            create!(Release {
                product: &product,
                kind: release.kind,
                label: &release.label,
                proof: release.proof.clone(),
            })
            .await?;
        }
        create!(Submission {
            product: &product,
            draft_file: file,
            proposed: &draft.content,
            sources: &draft.sources,
        })
        .await?;
        Ok(())
    })
    .await
}

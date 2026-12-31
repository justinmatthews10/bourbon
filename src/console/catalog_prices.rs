use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use laravel::console::{Console, command};
use laravel::db;
use laravel::model::update;
use laravel::numeric::Decimal;
use laravel::time::civil::Date;

use crate::catalog::kept_product::kept_id;
use crate::catalog::price_list::{self, Prices};
use crate::models::{Product, ProductStatus, Submission};

enum Outcome {
    Loaded,
    UpToDate,
    Skipped(&'static str),
    NotFound,
}

/// Load store prices from a list, for whiskeys that were imported from a draft file. A price that an admin changed
/// stays, and so does one of a whiskey that isn't on the list.
#[command("catalog:prices")]
pub async fn catalog_prices(
    /// The day the prices are from, such as 2026-12-01.
    date: Date,
    /// The list: the name of each draft file without .json, the price in dollars, and the bottle size it's for.
    #[arg(default_value = "data/seed/store-prices.csv")]
    list: PathBuf,
    console: &mut Console,
) -> laravel::Result<u8> {
    let read = fs::read_to_string(&list).map_err(|error| error.to_string());
    let prices = match read.and_then(|text| price_list::parse(&text)) {
        Ok(prices) => prices,
        Err(problem) => {
            console.error(format!("Can't read the list {}: {problem}", list.display()));
            return Ok(1);
        }
    };

    let imported = imported_from(&prices).await?;
    // A row about a merged whiskey is for the one that was kept, unless another row already is.
    let mut has_row: BTreeSet<u64> = imported.values().copied().collect();
    let (mut loaded, mut up_to_date, mut skipped, mut not_found) = (0, 0, 0, 0);
    for (draft, price) in &prices {
        let outcome = match imported.get(draft) {
            None => Outcome::NotFound,
            Some(&id) => match kept_id(i64::try_from(id)?).await? {
                None => load(id, price, date).await?,
                Some(kept) => {
                    let kept = u64::try_from(kept)?;
                    if has_row.insert(kept) {
                        load(kept, price, date).await?
                    } else {
                        Outcome::Skipped("It was merged into a whiskey that has a row already.")
                    }
                }
            },
        };
        match outcome {
            Outcome::Loaded => loaded += 1,
            Outcome::UpToDate => up_to_date += 1,
            Outcome::Skipped(reason) => {
                skipped += 1;
                console.warn(format!("{draft}: {reason}"));
            }
            Outcome::NotFound => {
                not_found += 1;
                console.error(format!(
                    "{draft}: No whiskey came from this draft. Run catalog:import first."
                ));
            }
        }
    }

    console.line(format!(
        "Loaded {loaded}. Already up to date: {up_to_date}. Skipped: {skipped}. Not found: {not_found}."
    ));
    Ok(u8::from(not_found > 0))
}

/// By draft, the whiskey that was imported from it.
async fn imported_from(prices: &Prices) -> laravel::Result<BTreeMap<String, u64>> {
    let files = prices.keys().map(|draft| format!("{draft}.json"));
    let submissions = Submission::query()
        .filter(Submission::draft_file.is_in(files))
        .get()
        .await?;
    let by_draft = submissions.into_iter().filter_map(|submission| {
        let file = submission.draft_file?;
        Some((file.strip_suffix(".json")?.to_owned(), submission.product_id))
    });
    Ok(by_draft.collect())
}

async fn load(id: u64, price: &Decimal, date: Date) -> laravel::Result<Outcome> {
    db::transaction(async |_| {
        let mut product = Product::query().lock_for_update().find_or_fail(id).await?;
        if product.status != ProductStatus::Approved {
            return Ok(Outcome::Skipped("It isn't approved."));
        }
        if product.store_price_edited_at.is_some() {
            return Ok(Outcome::Skipped("An admin set its price."));
        }
        if product.store_price.as_ref() == Some(price) && product.store_price_on == Some(date) {
            return Ok(Outcome::UpToDate);
        }

        // This also makes a new version, so an admin's page that was open can't put the old price back.
        update!(product {
            store_price: price.clone(),
            store_price_on: date
        })
        .await?;
        Ok(Outcome::Loaded)
    })
    .await
}

//! Everything someone keeps in the app, to take along. `docs/product/export-format.md` describes the shape for whoever
//! reads the file later: rename or remove nothing without raising `VERSION`.

pub mod csv;

use std::collections::{BTreeSet, HashMap};

use laravel::db;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::{
    Availability, Bottle, BottleStatus, FlavorTag, PriceRange, Product, Release, ReleaseKind, ShelfEntry, ShelfState,
    StopperLetter, Style, Tasting, User,
};
use crate::stash::lock;

pub const VERSION: u8 = 1;

#[derive(Clone, Debug, Serialize)]
pub struct Export {
    pub format: &'static str,
    pub version: u8,
    pub exported_at: Timestamp,
    /// By name.
    pub bourbons: Vec<Bourbon>,
}

/// One bourbon, with what the person did with it.
#[derive(Clone, Debug, Serialize)]
pub struct Bourbon {
    /// Its number in the catalog.
    pub id: u64,
    pub name: String,
    pub brand: String,
    pub distillery: String,
    pub styles: Vec<Style>,
    pub proof: Option<f64>,
    pub age_years: Option<i16>,
    pub mashbill: Mashbill,
    pub price_range: Option<PriceRange>,
    pub rarity: Option<&'static str>,
    /// `None` when it was taken off the shelf and only ratings are left.
    pub shelf: Option<ShelfState>,
    pub on_shelf_since: Option<Timestamp>,
    pub bottles: Vec<ExportedBottle>,
    pub ratings: Vec<Rating>,
}

/// Percent. `None` where the maker doesn't say.
#[derive(Clone, Debug, Serialize)]
pub struct Mashbill {
    pub corn: Option<i16>,
    pub rye: Option<i16>,
    pub wheat: Option<i16>,
    pub barley: Option<i16>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ExportedBottle {
    pub status: BottleStatus,
    pub release: Option<ExportedRelease>,
    pub price: Option<f64>,
    pub store: Option<String>,
    pub purchased_on: Option<Date>,
    pub size_ml: i16,
    pub opened_on: Option<Date>,
    pub finished_on: Option<Date>,
    /// Only for Blanton's.
    pub stopper_letter: Option<StopperLetter>,
    /// What the person says it counts for, in place of a store price.
    pub own_value: Option<f64>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Rating {
    pub tasted_on: Date,
    pub stars: Option<f64>,
    pub release: Option<ExportedRelease>,
    pub nose: Option<String>,
    pub palate: Option<String>,
    pub finish: Option<String>,
    pub flavors: Vec<String>,
}

/// A batch, year or barrel pick.
#[derive(Clone, Debug, Serialize)]
pub struct ExportedRelease {
    pub kind: ReleaseKind,
    pub label: String,
    /// `None` means the bourbon's proof.
    pub proof: Option<f64>,
}

/// Only what belongs to this person, whoever else has the same bourbons.
pub async fn of(user: &User) -> laravel::Result<Export> {
    let user = user.clone();
    db::transaction(async move |_| {
        // The person can't change their shelf between the queries, so the file doesn't contradict itself.
        lock::person(&user).await?;
        let entries = user.shelf_entries().get().await?;
        let bottles = user.bottles().with(Bottle::release).order_by(Bottle::id).get().await?;
        let tastings = user
            .tastings()
            .with((Tasting::release, Tasting::flavor_tags))
            .order_by(Tasting::tasted_on)
            .order_by(Tasting::id)
            .get()
            .await?;

        let ids: BTreeSet<u64> = entries
            .iter()
            .map(|entry| entry.product_id)
            .chain(bottles.iter().map(|bottle| bottle.product_id))
            .chain(tastings.iter().map(|tasting| tasting.product_id))
            .collect();
        let products = Product::query()
            .filter(Product::id.is_in(ids))
            .order_by(Product::name)
            .order_by(Product::id)
            .get()
            .await?;

        Ok(Export {
            format: "bourbon-export",
            version: VERSION,
            exported_at: laravel::now().into(),
            bourbons: put_together(products, entries, bottles, tastings),
        })
    })
    .await
}

fn put_together(
    products: Vec<Product>,
    entries: Vec<ShelfEntry>,
    bottles: Vec<Bottle>,
    tastings: Vec<Tasting>,
) -> Vec<Bourbon> {
    let mut entries: HashMap<_, _> = entries.into_iter().map(|entry| (entry.product_id, entry)).collect();
    let mut bottles_of: HashMap<u64, Vec<ExportedBottle>> = HashMap::new();
    for bottle in bottles {
        bottles_of
            .entry(bottle.product_id)
            .or_default()
            .push(ExportedBottle::from(bottle));
    }
    let mut ratings_of: HashMap<u64, Vec<Rating>> = HashMap::new();
    for tasting in tastings {
        ratings_of
            .entry(tasting.product_id)
            .or_default()
            .push(Rating::from(tasting));
    }

    products
        .into_iter()
        .map(|product| {
            let entry = entries.remove(&product.id);
            Bourbon {
                id: product.id,
                shelf: entry.as_ref().map(|entry| entry.state),
                on_shelf_since: entry.map(|entry| entry.created_at),
                bottles: bottles_of.remove(&product.id).unwrap_or_default(),
                ratings: ratings_of.remove(&product.id).unwrap_or_default(),
                proof: number(Some(&product.proof)),
                mashbill: Mashbill {
                    corn: product.corn_percent,
                    rye: product.rye_percent,
                    wheat: product.wheat_percent,
                    barley: product.barley_percent,
                },
                rarity: product.availability.map(rarity),
                name: product.name,
                brand: product.brand,
                distillery: product.distillery_name,
                styles: product.styles.to_vec(),
                age_years: product.age_years,
                price_range: product.price_range,
            }
        })
        .collect()
}

impl From<Bottle> for ExportedBottle {
    fn from(bottle: Bottle) -> Self {
        Self {
            status: bottle.status,
            release: bottle.release.as_ref().map(ExportedRelease::from),
            price: number(bottle.price.as_ref()),
            store: bottle.store,
            purchased_on: bottle.purchase_date,
            size_ml: bottle.size_ml,
            opened_on: bottle.opened_on,
            finished_on: bottle.finished_on,
            stopper_letter: bottle.stopper_letter,
            own_value: number(bottle.own_value.as_ref()),
        }
    }
}

impl From<Tasting> for Rating {
    fn from(tasting: Tasting) -> Self {
        let mut flavors: Vec<&FlavorTag> = tasting.flavor_tags.iter().collect();
        flavors.sort_by_key(|tag| tag.id);
        Self {
            tasted_on: tasting.tasted_on,
            stars: number(Some(&tasting.stars)),
            release: tasting.release.as_ref().map(ExportedRelease::from),
            flavors: flavors.into_iter().map(|tag| tag.name.clone()).collect(),
            nose: tasting.nose,
            palate: tasting.palate,
            finish: tasting.finish,
        }
    }
}

impl From<&Release> for ExportedRelease {
    fn from(release: &Release) -> Self {
        Self {
            kind: release.kind,
            label: release.label.clone(),
            proof: number(release.proof.as_ref()),
        }
    }
}

fn number(decimal: Option<&Decimal>) -> Option<f64> {
    decimal.and_then(Decimal::to_f64)
}

/// The words the app shows (`resources/js/components/rarity.tsx`).
fn rarity(availability: Availability) -> &'static str {
    match availability {
        Availability::Everyday => "common",
        Availability::Wide => "uncommon",
        Availability::Limited => "rare",
        Availability::Allocated => "epic",
        Availability::Discontinued => "legendary",
    }
}

#[cfg(test)]
mod tests {
    use laravel::time::civil::date;
    use serde_json::Value;

    use super::*;

    /// The document's own example, so the two can't drift apart.
    #[test]
    fn story_6_1_json_shape() -> Result<(), Box<dyn std::error::Error>> {
        let export = Export {
            format: "bourbon-export",
            version: VERSION,
            exported_at: "2026-12-27T18:00:00Z".parse()?,
            bourbons: vec![Bourbon {
                id: 12,
                name: "Copper Lantern Bonded".to_owned(),
                brand: "Copper Lantern".to_owned(),
                distillery: "Copper Lantern".to_owned(),
                styles: vec![Style::StraightBourbon, Style::BottledInBond],
                proof: Some(100.0),
                age_years: Some(4),
                mashbill: Mashbill {
                    corn: Some(75),
                    rye: Some(13),
                    wheat: None,
                    barley: Some(12),
                },
                price_range: Some(PriceRange::Two),
                rarity: Some(rarity(Availability::Wide)),
                shelf: Some(ShelfState::Owned),
                on_shelf_since: Some("2026-11-02T17:20:00Z".parse()?),
                bottles: vec![ExportedBottle {
                    status: BottleStatus::Open,
                    release: Some(ExportedRelease {
                        kind: ReleaseKind::Batch,
                        label: "Batch 7".to_owned(),
                        proof: Some(101.5),
                    }),
                    price: Some(49.99),
                    store: Some("Corner Spirits".to_owned()),
                    purchased_on: Some(date(2026, 11, 1)),
                    size_ml: 750,
                    opened_on: Some(date(2026, 11, 20)),
                    finished_on: None,
                    stopper_letter: None,
                    own_value: Some(65.0),
                }],
                ratings: vec![Rating {
                    tasted_on: date(2026, 11, 20),
                    stars: Some(4.5),
                    release: None,
                    nose: Some("Toffee".to_owned()),
                    palate: None,
                    finish: None,
                    flavors: vec!["Caramel".to_owned(), "Oak".to_owned()],
                }],
            }],
        };

        let document = include_str!("../../docs/product/export-format.md");
        let example = document
            .split("```json\n")
            .nth(1)
            .and_then(|rest| rest.split("```").next());
        let example: Value = serde_json::from_str(example.unwrap_or_default())?;
        assert_eq!(serde_json::to_value(&export)?, example);
        Ok(())
    }
}

use laravel::db::seeder;
use laravel::model::create;
use laravel::numeric::Decimal;

use crate::models::Style::*;
use crate::models::{Availability, PriceRange, Product, ProductAlias, ProductStatus, Release, ReleaseKind, Style};

type Sample = (
    &'static str,
    &'static str,
    &'static [Style],
    &'static str,
    Option<i16>,
    Availability,
);

/// Brand, name, styles, proof, age and availability. Every one is made up: never add a real brand here.
/// More than 20, so the search page has a second page.
#[rustfmt::skip]
const SAMPLES: [Sample; 25] = [
    ("Paper Heron", "Paper Heron", &[StraightBourbon], "90", None, Availability::Everyday),
    ("Paper Heron", "Paper Heron Small Batch", &[StraightBourbon, SmallBatch], "93", None, Availability::Wide),
    ("Paper Heron", "Paper Heron Single Barrel", &[StraightBourbon, SingleBarrel], "100", Some(8), Availability::Limited),
    ("Paper Heron", "Paper Heron Barrel Proof", &[StraightBourbon, CaskStrength], "121.4", Some(12), Availability::Allocated),
    ("Sleepy Anvil", "Sleepy Anvil", &[Bourbon], "80", None, Availability::Everyday),
    ("Sleepy Anvil", "Sleepy Anvil Bonded", &[BottledInBond], "100", Some(4), Availability::Wide),
    ("Sleepy Anvil", "Sleepy Anvil High Rye", &[StraightBourbon, HighRye], "95", Some(5), Availability::Wide),
    ("Sleepy Anvil", "Sleepy Anvil Night Shift", &[StraightBourbon, HighRye, CaskStrength], "117.8", Some(7), Availability::Limited),
    ("Marble Goose", "Marble Goose Wheated", &[StraightBourbon, Wheated], "90", None, Availability::Wide),
    ("Marble Goose", "Marble Goose 12 Year", &[StraightBourbon, Wheated], "95.6", Some(12), Availability::Allocated),
    ("Marble Goose", "Marble Goose Last Winter", &[StraightBourbon, Wheated], "107", Some(20), Availability::Discontinued),
    ("Ninth Fence", "Ninth Fence", &[StraightBourbon], "86", None, Availability::Everyday),
    ("Ninth Fence", "Ninth Fence Bottled in Bond", &[BottledInBond, StraightBourbon], "100", Some(6), Availability::Wide),
    ("Ninth Fence", "Ninth Fence Toasted Gate", &[StraightBourbon, SmallBatch], "99", None, Availability::Limited),
    ("Tin Rooster", "Tin Rooster", &[Bourbon], "80", Some(1), Availability::Everyday),
    ("Tin Rooster", "Tin Rooster Full Crow", &[Bourbon, CaskStrength], "114.3", None, Availability::Limited),
    ("Crooked Ladder", "Crooked Ladder Rung No. 7", &[StraightBourbon, SingleBarrel], "107", Some(7), Availability::Limited),
    ("Crooked Ladder", "Crooked Ladder Top Rung", &[StraightBourbon, SingleBarrel, CaskStrength], "130.2", Some(15), Availability::Discontinued),
    ("Fiddler’s Gap", "Fiddler’s Gap", &[StraightBourbon], "88", None, Availability::Everyday),
    ("Fiddler’s Gap", "Fiddler’s Gap Four-Grain Harvest Celebration Reserve", &[StraightBourbon, SmallBatch], "96", Some(9), Availability::Allocated),
    ("Salt Owl", "Salt Owl", &[Bourbon, SmallBatch], "92", None, Availability::Wide),
    ("Salt Owl", "Salt Owl High Rye", &[Bourbon, HighRye], "98", Some(3), Availability::Wide),
    ("Velvet Plough", "Velvet Plough", &[StraightBourbon, Wheated], "91", None, Availability::Everyday),
    ("Velvet Plough", "Velvet Plough Bonded", &[BottledInBond, Wheated], "100", Some(5), Availability::Limited),
    ("Hollow Drum", "Hollow Drum", &[Bourbon], "84", None, Availability::Everyday),
];

/// Made-up approved bourbons for local work and the browser tests.
#[seeder]
pub async fn catalog() -> laravel::Result<()> {
    for (brand, name, styles, proof, age_years, availability) in SAMPLES {
        create!(Product::factory() {
            name: name,
            brand: brand,
            distillery_name: format!("{brand} Distilling"),
            styles: styles.to_vec(),
            proof: proof.parse::<Decimal>()?,
            age_years: age_years,
            availability: availability,
            status: ProductStatus::Approved,
            description: format!("{name} is a made-up bourbon. It's here to try the app with."),
        })
        .await?;
    }
    complete_entry().await
}

/// One bourbon with every field filled in.
async fn complete_entry() -> laravel::Result<()> {
    let product = create!(Product::factory() {
        name: "Lantern Moth Barrel Proof",
        brand: "Lantern Moth",
        distillery_name: "sourced (Made-Up Hollow)",
        styles: vec![StraightBourbon, Wheated, CaskStrength],
        proof: "118.6".parse::<Decimal>()?,
        age_years: 10_i16,
        corn_percent: 70_i16,
        rye_percent: 0_i16,
        wheat_percent: 20_i16,
        barley_percent: 10_i16,
        price_range: PriceRange::Four,
        availability: Availability::Allocated,
        status: ProductStatus::Approved,
        description: "A made-up bourbon with every detail filled in. It comes out twice a year, at whatever proof \
                      the barrels give.",
    })
    .await?;
    for name in ["Moth BP", "Lantern Moth Cask Strength"] {
        create!(ProductAlias::factory() { product: &product, name: name }).await?;
    }
    for (kind, label, proof, availability) in [
        (ReleaseKind::Batch, "Batch A124", Some("119.2"), None),
        (ReleaseKind::Batch, "Batch B924", None, None),
        (ReleaseKind::Year, "2019", Some("121"), Some(Availability::Discontinued)),
        (ReleaseKind::Pick, "Corner Shop barrel 12", Some("116.05"), None),
    ] {
        create!(Release::factory() {
            product: &product,
            kind: kind,
            label: label,
            proof: proof.map(str::parse::<Decimal>).transpose()?,
            availability: availability,
        })
        .await?;
    }
    Ok(())
}

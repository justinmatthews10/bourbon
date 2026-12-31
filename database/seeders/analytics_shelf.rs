use std::collections::HashMap;

use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::time::civil::Date;
use laravel::time::{ToSpan, today};
use serde::Deserialize;

use crate::models::{
    Availability, BottleStatus, FlavorTag, Product, ProductStatus, Release, ReleaseKind, Style, Submission, User,
};
use crate::stash::tastings::{self, TastingForm};
use crate::stash::{NewBottles, bottles};

/// The numbers it has to give are worked out by hand in `docs/tech/analytics-expected.md`.
const FILE: &str = include_str!("../../tests/fixtures/analytics_shelf/shelf.json");

#[derive(Deserialize)]
struct Shelf {
    today: Date,
    store_prices_on: Date,
    products: Vec<Whiskey>,
    bottles: Vec<OneBottle>,
    tastings: Vec<OneTasting>,
}

#[derive(Deserialize)]
struct Whiskey {
    key: String,
    name: String,
    distillery: String,
    /// `None` for one that nobody approved yet.
    availability: Option<Availability>,
    proof: Decimal,
    store_price: Option<Decimal>,
    styles: Vec<Style>,
    #[serde(default)]
    releases: Vec<Batch>,
}

#[derive(Deserialize)]
struct Batch {
    label: String,
    availability: Option<Availability>,
    proof: Decimal,
}

#[derive(Deserialize)]
struct OneBottle {
    product: String,
    release: Option<String>,
    status: BottleStatus,
    price: Option<Decimal>,
    own_value: Option<Decimal>,
    size_ml: Option<i16>,
    bought: Option<Date>,
    opened: Option<Date>,
    finished: Option<Date>,
}

#[derive(Deserialize)]
struct OneTasting {
    product: String,
    release: Option<String>,
    on: Date,
    stars: Decimal,
    tags: Vec<String>,
}

/// Ids by whiskey, and by whiskey and release.
type Ids = HashMap<(String, Option<String>), u64>;

/// A demo person with this shelf, as if today were the file's "today". Every date moves along, so the charts stay full
/// as months pass.
pub(super) async fn seed() -> laravel::Result<()> {
    let person = create!(User::factory() { name: "Stats Demo", email: "stats@example.test" }).await?;
    let shelf = read()?;
    let months = months_between(shelf.today, today());
    fill(&person, shelf, months).await
}

/// The shelf with exactly the file's own dates. For tests, which set the clock to the file's "today" first.
pub async fn as_written(person: &User) -> laravel::Result<()> {
    fill(person, read()?, 0).await
}

fn read() -> laravel::Result<Shelf> {
    Ok(serde_json::from_str(FILE)?)
}

fn months_between(from: Date, to: Date) -> i32 {
    let months = |day: Date| i32::from(day.year()) * 12 + i32::from(day.month());
    months(to) - months(from)
}

async fn fill(person: &User, shelf: Shelf, months: i32) -> laravel::Result<()> {
    let ids = add_whiskeys(person, shelf.products, shelf.store_prices_on).await?;
    for bottle in shelf.bottles {
        add_bottle(person, &ids, bottle, months).await?;
    }
    for tasting in shelf.tastings {
        add_tasting(person, &ids, tasting, months).await?;
    }
    Ok(())
}

async fn add_whiskeys(person: &User, whiskeys: Vec<Whiskey>, prices_on: Date) -> laravel::Result<Ids> {
    let mut ids = Ids::new();
    for whiskey in whiskeys {
        // The catalog has none without a style, so that one is the person's own suggestion, still waiting for review.
        let is_suggestion = whiskey.styles.is_empty();
        let status = if is_suggestion {
            ProductStatus::Draft
        } else {
            ProductStatus::Approved
        };
        let product = create!(Product::factory() {
            name: whiskey.name.as_str(),
            brand: whiskey.name.as_str(),
            distillery_name: whiskey.distillery.as_str(),
            styles: whiskey.styles,
            proof: whiskey.proof,
            store_price_on: whiskey.store_price.as_ref().map(|_| prices_on),
            store_price: whiskey.store_price,
            status: status,
            availability: whiskey.availability,
        })
        .await?;
        if is_suggestion {
            create!(Submission::factory() { product: &product, submitter: person }).await?;
        }
        for batch in whiskey.releases {
            let release = create!(Release {
                product: &product,
                kind: ReleaseKind::Batch,
                label: batch.label.as_str(),
                proof: batch.proof,
                availability: batch.availability,
            })
            .await?;
            ids.insert((whiskey.key.clone(), Some(batch.label)), release.id);
        }
        ids.insert((whiskey.key, None), product.id);
    }
    Ok(ids)
}

fn find(ids: &Ids, product: &str, release: Option<String>) -> laravel::Result<(u64, Option<u64>)> {
    let id = |release| {
        let key = (product.to_owned(), release);
        ids.get(&key)
            .copied()
            .ok_or_else(|| laravel::Error::msg(format!("{key:?} isn't in the shelf file")))
    };
    let release = release.map(|label| id(Some(label))).transpose()?;
    Ok((id(None)?, release))
}

/// The first date moves by whole months, so it stays in the same place of its month. The others move by as many days, so
/// the bottle lasts as long as before.
async fn add_bottle(person: &User, ids: &Ids, bottle: OneBottle, months: i32) -> laravel::Result<()> {
    let days = match bottle.bought.or(bottle.opened) {
        Some(first) => first.until(first.checked_add(months.months())?)?.get_days(),
        None => 0,
    };
    let moved = |day: Option<Date>| day.map(|day| day.checked_add(days.days())).transpose();
    let (product_id, release_id) = find(ids, &bottle.product, bottle.release)?;
    let usual = NewBottles::default();
    let new = NewBottles {
        release_id,
        price: bottle.price,
        purchase_date: moved(bottle.bought)?,
        size_ml: bottle.size_ml.unwrap_or(usual.size_ml),
        ..usual
    };
    let added = bottles::add(person, product_id, &new).await?;
    let added = added.and_then(|added| added.bottles.into_iter().next());
    let mut added = added.ok_or_else(|| laravel::Error::msg("no bottle was added"))?;
    if let Some(own_value) = bottle.own_value {
        update!(added { own_value: own_value }).await?;
    }
    let id = added.id;

    let mut status = BottleStatus::Sealed;
    if let Some(on) = moved(bottle.opened)? {
        bottles::open(person, id, on).await?;
        status = BottleStatus::Open;
    }
    if let Some(on) = moved(bottle.finished)? {
        bottles::finish(person, id, status, on).await?;
        status = BottleStatus::Finished;
    }
    if status != bottle.status {
        return Err(laravel::Error::msg("a bottle's status and dates don't match"));
    }
    Ok(())
}

async fn add_tasting(person: &User, ids: &Ids, tasting: OneTasting, months: i32) -> laravel::Result<()> {
    let (product_id, release_id) = find(ids, &tasting.product, tasting.release)?;
    let mut flavor_tags = Vec::new();
    for name in tasting.tags {
        let tag = FlavorTag::query()
            .filter(FlavorTag::name.eq(name))
            .first_or_fail()
            .await?;
        flavor_tags.push(tag.id);
    }
    let form = TastingForm {
        stars: tasting.stars,
        tasted_on: tasting.on.checked_add(months.months())?,
        release_id,
        nose: None,
        palate: None,
        finish: None,
        flavor_tags,
    };
    tastings::rate(person, product_id, &form, u64::MAX).await?;
    Ok(())
}

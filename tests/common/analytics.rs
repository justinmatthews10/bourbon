use app::models::{Bottle, BottleStatus, Product, Tasting, User};
use app::seeders::analytics_shelf;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::testing::MakesHttpRequests;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, date};
use serde_json::Value;

/// Stops the clock at noon on this day.
pub fn set_today(app: &Application, day: Date) -> laravel::Result<()> {
    app.travel_to(format!("{day}T12:00:00Z").parse::<Timestamp>()?);
    Ok(())
}

/// Someone with the fixture shelf, on the day it's about. Its numbers: `docs/tech/analytics-expected.md`.
pub async fn fixture_person(app: &Application) -> laravel::Result<User> {
    set_today(app, date(2026, 6, 15))?;
    let person = User::factory().create().await?;
    analytics_shelf::as_written(&person).await?;
    Ok(person)
}

/// What the page gets for one part of it, such as `flavors`.
pub async fn shown(app: &Application, person: &User, part: &str) -> Value {
    let mut shown = Value::Null;
    app.get("/analytics")
        .acting_as(person)
        .await
        .assert_ok()
        .assert_inertia()
        .satisfies(part, |value: Value| {
            shown = value;
            true
        });
    shown
}

/// The names of the whiskeys in a list on the page, such as `buy_again`, in order.
pub async fn listed(app: &Application, person: &User, part: &str) -> Vec<String> {
    let list = shown(app, person, part).await;
    let whiskeys = shown(app, person, "whiskeys").await;
    let lines = list["whiskeys"].as_array().unwrap().iter();
    lines
        .map(|line| whiskeys[line["id"].to_string()]["name"].as_str().unwrap().to_owned())
        .collect()
}

/// A whiskey from this distillery, in the catalog.
pub async fn from(distillery: &str) -> laravel::Result<Product> {
    create!(Product::factory().approved() { distillery_name: distillery }).await
}

/// This many sealed bottles, without a price or a date.
pub async fn own(person: &User, product: &Product, bottles: usize) -> laravel::Result<()> {
    for _ in 0..bottles {
        bought(person, product, None, None).await?;
    }
    Ok(())
}

pub async fn open(person: &User, product: &Product) -> laravel::Result<Bottle> {
    create!(Bottle {
        user: person,
        product: product,
        status: BottleStatus::Open,
        opened_on: date(2026, 3, 7)
    })
    .await
}

pub async fn finished(person: &User, product: &Product) -> laravel::Result<Bottle> {
    create!(Bottle {
        user: person,
        product: product,
        status: BottleStatus::Finished,
        finished_on: date(2026, 3, 7)
    })
    .await
}

/// A sealed bottle bought on this day, or with a day or price that isn't known.
pub async fn bought(
    person: &User,
    product: &Product,
    price: Option<&str>,
    on: Option<Date>,
) -> laravel::Result<Bottle> {
    let price = price.map(str::parse::<Decimal>).transpose()?;
    create!(Bottle {
        user: person,
        product: product,
        price: price,
        purchase_date: on
    })
    .await
}

pub async fn rated(person: &User, product: &Product, stars: &str, on: Date) -> laravel::Result<Tasting> {
    create!(Tasting {
        user: person,
        product: product,
        stars: stars.parse::<Decimal>()?,
        tasted_on: on
    })
    .await
}

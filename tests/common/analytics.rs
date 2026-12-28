use app::models::{Bottle, Product, Tasting, User};
use app::seeders::analytics_shelf;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::testing::MakesHttpRequests;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde_json::Value;

/// Stops the clock at noon on this day.
pub fn set_today(app: &Application, day: Date) -> laravel::Result<()> {
    app.travel_to(format!("{day}T12:00:00Z").parse::<Timestamp>()?);
    Ok(())
}

/// Someone with the fixture shelf, on the day it's about. Its numbers: `docs/tech/analytics-expected.md`.
pub async fn fixture_person(app: &Application) -> laravel::Result<User> {
    set_today(app, laravel::time::civil::date(2026, 6, 15))?;
    let person = User::factory().create().await?;
    analytics_shelf::as_written(&person).await?;
    Ok(person)
}

/// What the page gets for one part of it, such as `spending`.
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

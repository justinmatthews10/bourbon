//! What the shelf costs at store prices (story 7.13).

mod common;

use app::models::{Bottle, BottleStatus, Product, ProductStatus, User};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::date;
use serde_json::{Value, json};

use common::analytics::{fixture_person, shown};
use common::{bourbon, person_and_bourbon, suggested_by};

/// The size and own value of one sealed bottle.
type Sealed<'a> = (i16, Option<&'a str>);

async fn priced(name: &str, store_price: &str) -> laravel::Result<Product> {
    let mut product = bourbon(name).await?;
    update!(product {
        store_price: store_price.parse::<Decimal>()?,
        store_price_on: date(2026, 12, 1),
    })
    .await?;
    Ok(product)
}

async fn own(person: &User, product: &Product, (size_ml, own_value): Sealed<'_>) -> laravel::Result<Bottle> {
    let own_value = own_value.map(str::parse::<Decimal>).transpose()?;
    create!(Bottle {
        user: person,
        product: product,
        size_ml: size_ml,
        own_value: own_value
    })
    .await
}

async fn total(app: &Application, person: &User) -> Value {
    shown(app, person, "at_store_prices").await["total"].clone()
}

#[laravel::test]
async fn story_7_13_matches_fixture(app: Application) -> laravel::Result<()> {
    let person = fixture_person(&app).await?;
    let expected = json!({
        "total": "640", "not_counted": 2, "own_values": 2, "oldest_price_on": "2026-06-01",
    });
    assert_eq!(shown(&app, &person, "at_store_prices").await, expected);
    assert_eq!(shown(&app, &person, "summary").await["paid"], "360.00");
    Ok(())
}

#[laravel::test]
async fn story_7_13_sealed_and_open_count_in_full_and_finished_never(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let product = priced("Zinc Heron", "40").await?;
    own(&person, &product, (750, None)).await?;
    let mut open = own(&person, &product, (750, None)).await?;
    update!(open {
        status: BottleStatus::Open,
        opened_on: date(2026, 3, 7)
    })
    .await?;
    assert_eq!(total(&app, &person).await, "80");

    for own_value in [None, Some("500")] {
        let mut finished = own(&person, &product, (750, own_value)).await?;
        update!(finished {
            status: BottleStatus::Finished,
            finished_on: date(2026, 3, 7)
        })
        .await?;
    }
    let expected = json!({ "total": "80", "not_counted": 0, "own_values": 0, "oldest_price_on": "2026-12-01" });
    assert_eq!(shown(&app, &person, "at_store_prices").await, expected);
    Ok(())
}

#[laravel::test]
async fn story_7_13_store_price_goes_by_size(app: Application) -> laravel::Result<()> {
    for (size_ml, expected) in [(375, "15"), (700, "28"), (750, "30"), (1000, "40"), (1750, "70")] {
        let person = User::factory().create().await?;
        let product = priced(&format!("Zinc Heron {size_ml}"), "30").await?;
        own(&person, &product, (size_ml, None)).await?;
        assert_eq!(total(&app, &person).await, expected, "{size_ml} ml");
    }
    Ok(())
}

/// Someone's own value is for the bottle they have, so its size changes nothing. A typed 0 is a value.
#[laravel::test]
async fn story_7_13_own_value_comes_before_the_store_price(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let product = priced("Zinc Heron", "40").await?;
    own(&person, &product, (1750, Some("61"))).await?;
    let expected = json!({ "total": "61", "not_counted": 0, "own_values": 1, "oldest_price_on": null });
    assert_eq!(shown(&app, &person, "at_store_prices").await, expected);

    own(&person, &product, (750, Some("0"))).await?;
    let expected = json!({ "total": "61", "not_counted": 0, "own_values": 2, "oldest_price_on": null });
    assert_eq!(shown(&app, &person, "at_store_prices").await, expected);
    Ok(())
}

/// To the dollar under $100, to $10 from there on. Halves go up.
#[laravel::test]
async fn story_7_13_rounds_only_the_sum(app: Application) -> laravel::Result<()> {
    for (values, expected) in [
        (vec!["45.49"], "45"),
        (vec!["45.50"], "46"),
        (vec!["99.49"], "99"),
        (vec!["99.99"], "100"),
        (vec!["100"], "100"),
        (vec!["104.99"], "100"),
        (vec!["105"], "110"),
        (vec!["1244.99"], "1240"),
        (vec!["1245"], "1250"),
        (vec!["10.40", "10.40", "10.40"], "31"),
        (vec!["34.60", "34.60", "35.79"], "100"),
    ] {
        let (person, product) = person_and_bourbon().await?;
        for value in &values {
            own(&person, &product, (750, Some(value))).await?;
        }
        assert_eq!(total(&app, &person).await, expected, "{values:?}");
    }
    Ok(())
}

/// 34.98666… and 35.01333… and 35 make exactly 105, which thirds that were cut off before adding would miss.
#[laravel::test]
async fn story_7_13_thirds_add_up_to_exactly_half(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    for price in ["26.24", "26.25", "26.26"] {
        let product = priced(&format!("Zinc Heron {price}"), price).await?;
        own(&person, &product, (1000, None)).await?;
    }
    assert_eq!(total(&app, &person).await, "110");
    Ok(())
}

#[laravel::test]
async fn story_7_13_without_any_price_there_is_no_total(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let nothing = json!({ "total": null, "not_counted": 0, "own_values": 0, "oldest_price_on": null });
    assert_eq!(shown(&app, &person, "at_store_prices").await, nothing);

    own(&person, &product, (750, None)).await?;
    own(&person, &product, (375, None)).await?;
    let expected = json!({ "total": null, "not_counted": 2, "own_values": 0, "oldest_price_on": null });
    assert_eq!(shown(&app, &person, "at_store_prices").await, expected);
    Ok(())
}

#[laravel::test]
async fn story_7_13_a_suggestion_gets_no_store_price(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    for status in [ProductStatus::Draft, ProductStatus::Rejected] {
        let mut suggested = priced(&format!("Zinc Heron {status:?}"), "40").await?;
        update!(suggested { status: status }).await?;
        suggested_by(&person, &suggested).await?;
        own(&person, &suggested, (750, None)).await?;
        own(&person, &suggested, (750, Some("30"))).await?;
    }
    let expected = json!({ "total": "60", "not_counted": 2, "own_values": 2, "oldest_price_on": null });
    assert_eq!(shown(&app, &person, "at_store_prices").await, expected);
    Ok(())
}

/// Only of the prices that count.
#[laravel::test]
async fn story_7_13_says_how_old_the_oldest_price_is(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    for (name, day, own_value) in [
        ("Newer", date(2026, 12, 1), None),
        ("Older", date(2026, 5, 1), None),
        ("Oldest", date(2025, 1, 1), Some("40")),
    ] {
        let mut product = priced(name, "40").await?;
        update!(product { store_price_on: day }).await?;
        own(&person, &product, (750, own_value)).await?;
    }
    let shown = shown(&app, &person, "at_store_prices").await;
    assert_eq!(shown["oldest_price_on"], "2026-05-01");
    Ok(())
}

#[laravel::test]
async fn sec_7_13_only_my_bottles(app: Application) -> laravel::Result<()> {
    let (person, other) = (User::factory().create().await?, User::factory().create().await?);
    let product = priced("Zinc Heron", "40").await?;
    own(&other, &product, (750, None)).await?;
    own(&other, &product, (750, Some("90"))).await?;
    own(&other, &bourbon("Tin Weathervane").await?, (750, None)).await?;
    let nothing = json!({ "total": null, "not_counted": 0, "own_values": 0, "oldest_price_on": null });
    assert_eq!(shown(&app, &person, "at_store_prices").await, nothing);
    Ok(())
}

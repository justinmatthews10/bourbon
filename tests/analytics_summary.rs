//! What's on the shelf, and what it cost (story 7.1).

mod common;

use app::models::{Bottle, BottleStatus, Product, User};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::{Date, date};
use serde_json::{Value, json};

use common::analytics::{bought, fixture_person, shown};
use common::person_and_bourbon;

const DAY: Date = date(2026, 3, 7);

async fn open(person: &User, product: &Product, price: Option<&str>, size_ml: i16) -> laravel::Result<Bottle> {
    let price = price.map(str::parse::<Decimal>).transpose()?;
    create!(Bottle {
        user: person,
        product: product,
        price: price,
        size_ml: size_ml,
        status: BottleStatus::Open,
        opened_on: DAY
    })
    .await
}

async fn finished(person: &User, product: &Product, price: Option<&str>) -> laravel::Result<Bottle> {
    let price = price.map(str::parse::<Decimal>).transpose()?;
    create!(Bottle {
        user: person,
        product: product,
        price: price,
        status: BottleStatus::Finished,
        finished_on: DAY
    })
    .await
}

#[laravel::test]
async fn story_7_1_matches_fixture(app: Application) -> laravel::Result<()> {
    let person = fixture_person(&app).await?;
    let expected = json!({
        "sealed": 5, "open": 5, "finished": 7,
        "paid": "360.00", "paid_not_counted": 2,
        "per_pour": "2.55", "per_pour_not_counted": 1,
    });
    assert_eq!(shown(&app, &person, "summary").await, expected);
    Ok(())
}

#[laravel::test]
async fn story_7_1_paid_counts_sealed_and_open_only(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    for price in [Some("40"), Some("60"), None] {
        bought(&person, &product, price, None).await?;
    }
    open(&person, &product, Some("30"), 750).await?;
    finished(&person, &product, Some("500")).await?;
    finished(&person, &product, None).await?;

    let summary = shown(&app, &person, "summary").await;
    assert_eq!(summary["paid"], "130.00");
    assert_eq!(summary["paid_not_counted"], 1);
    assert_eq!([&summary["sealed"], &summary["open"], &summary["finished"]], [3, 1, 2]);
    Ok(())
}

#[laravel::test]
async fn story_7_1_unpriced_not_counted_as_zero(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    open(&person, &product, None, 750).await?;
    let summary = shown(&app, &person, "summary").await;
    assert_eq!([&summary["paid"], &summary["per_pour"]], [&Value::Null, &Value::Null]);
    assert_eq!([&summary["paid_not_counted"], &summary["per_pour_not_counted"]], [1, 1]);

    // Two without a price don't pull the average down.
    open(&person, &product, Some("50"), 750).await?;
    open(&person, &product, None, 750).await?;
    let summary = shown(&app, &person, "summary").await;
    assert_eq!([&summary["paid"], &summary["per_pour"]], ["50.00", "2.96"]);
    assert_eq!([&summary["paid_not_counted"], &summary["per_pour_not_counted"]], [2, 2]);
    Ok(())
}

#[laravel::test]
async fn story_7_1_a_typed_zero_is_a_price(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    open(&person, &product, Some("0"), 750).await?;
    let summary = shown(&app, &person, "summary").await;
    assert_eq!([&summary["paid"], &summary["per_pour"]], ["0.00", "0.00"]);
    assert_eq!([&summary["paid_not_counted"], &summary["per_pour_not_counted"]], [0, 0]);

    open(&person, &product, Some("50"), 750).await?;
    assert_eq!(shown(&app, &person, "summary").await["per_pour"], "1.48");
    Ok(())
}

#[laravel::test]
async fn story_7_1_cost_per_pour_uses_size(app: Application) -> laravel::Result<()> {
    // The last one is exactly 5.545, and halves round up.
    for (price, size_ml, per_pour) in [
        ("50", 750, "2.96"),
        ("50", 375, "5.91"),
        ("50", 1750, "1.27"),
        ("125", 1000, "5.55"),
    ] {
        let (person, product) = person_and_bourbon().await?;
        open(&person, &product, Some(price), size_ml).await?;
        assert_eq!(shown(&app, &person, "summary").await["per_pour"], per_pour, "{size_ml}");
    }
    Ok(())
}

/// Bottles of different sizes count the same: 2.9573 and 5.9147 make 4.44, not the 3.94 of all their pours together.
#[laravel::test]
async fn story_7_1_cost_per_pour_is_the_average_of_open_bottles(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    bought(&person, &product, Some("900"), None).await?;
    finished(&person, &product, Some("900")).await?;
    let summary = shown(&app, &person, "summary").await;
    assert_eq!(summary["per_pour"], Value::Null);
    assert_eq!(summary["per_pour_not_counted"], 0);

    open(&person, &product, Some("50"), 750).await?;
    open(&person, &product, Some("50"), 375).await?;
    assert_eq!(shown(&app, &person, "summary").await["per_pour"], "4.44");
    Ok(())
}

#[laravel::test]
async fn story_7_1_starts_with_the_first_bottle(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    assert_eq!(shown(&app, &person, "summary").await, Value::Null);

    finished(&person, &product, Some("40")).await?;
    let expected = json!({
        "sealed": 0, "open": 0, "finished": 1,
        "paid": null, "paid_not_counted": 0,
        "per_pour": null, "per_pour_not_counted": 0,
    });
    assert_eq!(shown(&app, &person, "summary").await, expected);
    Ok(())
}

#[laravel::test]
async fn story_7_1_only_my_bottles(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let other = User::factory().create().await?;
    bought(&other, &product, Some("60"), None).await?;
    bought(&other, &product, None, None).await?;
    open(&other, &product, Some("90"), 750).await?;
    open(&other, &product, None, 750).await?;
    finished(&other, &product, Some("20")).await?;
    assert_eq!(shown(&app, &person, "summary").await, Value::Null);

    open(&person, &product, Some("50"), 750).await?;
    let expected = json!({
        "sealed": 0, "open": 1, "finished": 0,
        "paid": "50.00", "paid_not_counted": 0,
        "per_pour": "2.96", "per_pour_not_counted": 0,
    });
    assert_eq!(shown(&app, &person, "summary").await, expected);
    Ok(())
}

/// The app knows what someone paid, and what a whiskey costs in a store (`decisions.md` J). The browser test `story_7_page_words` reads the page's own words.
#[laravel::test]
async fn story_7_1_no_market_wording(app: Application) -> laravel::Result<()> {
    let person = fixture_person(&app).await?;
    for part in [
        "summary",
        "at_store_prices",
        "buy_again",
        "not_tried",
        "distilleries",
        "styles",
        "best_styles",
        "rarities",
        "price_and_rating",
        "flavors",
        "proof",
        "whiskeys",
    ] {
        for text in texts(&shown(&app, &person, part).await) {
            assert_eq!(forbidden_word(&text), None, "{part}: {text}");
        }
    }
    Ok(())
}

fn texts(shown: &Value) -> Vec<String> {
    match shown {
        Value::String(text) => vec![text.clone()],
        Value::Array(items) => items.iter().flat_map(texts).collect(),
        Value::Object(fields) => fields.values().flat_map(texts).collect(),
        _ => Vec::new(),
    }
}

fn forbidden_word(text: &str) -> Option<&'static str> {
    let text = text.to_lowercase();
    let is_there = |word: &&str| match *word {
        "value" => text
            .split(|letter: char| !letter.is_alphanumeric())
            .any(|part| part == "value"),
        word => text.contains(word),
    };
    ["worth", "market", "resale", "value"].into_iter().find(is_there)
}

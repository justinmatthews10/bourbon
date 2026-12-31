//! What someone loves and is running low on (story 7.8).

mod common;

use app::models::{Bottle, BottleStatus, Product, User};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::{Date, date};
use serde_json::{Value, json};

use common::analytics::{bought, finished, fixture_person, listed, open, own, rated, shown};
use common::{bourbon, person_and_bourbon};

const DAY: Date = date(2026, 3, 7);

async fn loved(person: &User, name: &str, stars: &[&str]) -> laravel::Result<Product> {
    let product = bourbon(name).await?;
    for stars in stars {
        rated(person, &product, stars, DAY).await?;
    }
    Ok(product)
}

async fn first(app: &Application, person: &User) -> Value {
    shown(app, person, "buy_again").await["whiskeys"][0].clone()
}

#[laravel::test]
async fn story_7_8_matches_fixture(app: Application) -> laravel::Result<()> {
    let person = fixture_person(&app).await?;
    assert_eq!(
        listed(&app, &person, "buy_again").await,
        ["Dusty Compass", "Hollow Thimble"]
    );
    let mut list = shown(&app, &person, "buy_again").await;
    for line in list["whiskeys"].as_array_mut().unwrap() {
        line.as_object_mut().unwrap().remove("id");
    }
    let expected = json!({
        "whiskeys": [
            { "stars": "4.5", "on_shelf": 1, "had_bottle": true, "last_paid": "55.00" },
            { "stars": "4.0", "on_shelf": 0, "had_bottle": false, "last_paid": null },
        ],
        "total": 2,
    });
    assert_eq!(list, expected);
    Ok(())
}

#[laravel::test]
async fn story_7_8_needs_4_stars_before_rounding(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    loved(&person, "Just Enough", &["3.5", "4.5"]).await?;
    // 3.958, which the page would write as 4.
    let mut almost = ["4"; 12];
    almost[0] = "3.5";
    loved(&person, "Almost", &almost).await?;
    assert_eq!(listed(&app, &person, "buy_again").await, ["Just Enough"]);
    Ok(())
}

#[laravel::test]
async fn story_7_8_at_most_one_bottle_on_the_shelf(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let heron = loved(&person, "Zinc Heron", &["5"]).await?;
    finished(&person, &heron).await?;
    finished(&person, &heron).await?;
    let line = first(&app, &person).await;
    assert_eq!((&line["on_shelf"], &line["had_bottle"]), (&json!(0), &json!(true)));

    open(&person, &heron).await?;
    assert_eq!(first(&app, &person).await["on_shelf"], 1);

    own(&person, &heron, 1).await?;
    assert_eq!(
        shown(&app, &person, "buy_again").await,
        json!({ "whiskeys": [], "total": 0 })
    );
    Ok(())
}

#[laravel::test]
async fn story_7_8_last_paid_is_the_newest_purchase_with_a_price(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let heron = loved(&person, "Zinc Heron", &["5"]).await?;
    let mut paid = Vec::new();
    for (price, on) in [
        (None, None),
        (Some("70"), None),
        (Some("40"), Some(date(2026, 1, 5))),
        (Some("35.50"), Some(date(2025, 1, 5))),
        (None, Some(date(2026, 2, 5))),
        (Some("45"), Some(date(2026, 1, 5))),
        (Some("0"), Some(date(2026, 3, 5))),
    ] {
        create!(Bottle {
            user: &person,
            product: &heron,
            status: BottleStatus::Finished,
            finished_on: DAY,
            price: price.map(str::parse::<Decimal>).transpose()?,
            purchase_date: on
        })
        .await?;
        paid.push(first(&app, &person).await["last_paid"].clone());
    }
    // Without a day it counts only until there's one with a day. On the same day, the one added last.
    assert_eq!(
        paid,
        [
            Value::Null,
            json!("70.00"),
            json!("40.00"),
            json!("40.00"),
            json!("40.00"),
            json!("45.00"),
            json!("0.00")
        ]
    );
    Ok(())
}

#[laravel::test]
async fn story_7_8_most_stars_then_fewer_bottles_then_name(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    // 4.25 and 4.333…, both shown as 4.3.
    loved(&person, "Aa Lower", &["4", "4.5"]).await?;
    loved(&person, "Higher", &["4", "4.5", "4.5"]).await?;
    let one_left = loved(&person, "Amber", &["5"]).await?;
    own(&person, &one_left, 1).await?;
    loved(&person, "zinc", &["5"]).await?;
    loved(&person, "Birch", &["5"]).await?;
    assert_eq!(
        listed(&app, &person, "buy_again").await,
        ["Birch", "zinc", "Amber", "Higher", "Aa Lower"]
    );
    Ok(())
}

#[laravel::test]
async fn story_7_8_the_first_10_and_how_many_there_are(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    for number in 10..22 {
        loved(&person, &format!("Heron {number}"), &["5"]).await?;
    }
    let names = listed(&app, &person, "buy_again").await;
    assert_eq!(names.len(), 10);
    assert_eq!((names[0].as_str(), names[9].as_str()), ("Heron 10", "Heron 19"));
    assert_eq!(shown(&app, &person, "buy_again").await["total"], 12);
    Ok(())
}

#[laravel::test]
async fn sec_7_8_only_my_bottles_and_ratings(app: Application) -> laravel::Result<()> {
    let (person, heron) = person_and_bourbon().await?;
    let other = User::factory().create().await?;
    rated(&other, &heron, "5", DAY).await?;
    bought(&other, &heron, Some("99"), Some(DAY)).await?;
    own(&other, &heron, 2).await?;
    assert_eq!(shown(&app, &person, "buy_again").await["total"], 0);

    rated(&person, &heron, "4", DAY).await?;
    let expected = json!({ "id": heron.id, "stars": "4.0", "on_shelf": 0, "had_bottle": false, "last_paid": null });
    assert_eq!(first(&app, &person).await, expected);
    Ok(())
}

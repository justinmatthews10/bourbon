//! How long a bottle lasts once it's open (story 7.5).

mod common;

use app::models::{Bottle, BottleStatus, Product, User};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::time::civil::{Date, date};
use serde_json::{Value, json};

use common::analytics::{fixture_person, set_today, shown};
use common::{bourbon, person_and_bourbon};

const TODAY: Date = date(2026, 6, 15);

async fn finished(person: &User, product: &Product, opened: Option<Date>) -> laravel::Result<Bottle> {
    create!(Bottle {
        user: person,
        product: product,
        status: BottleStatus::Finished,
        opened_on: opened,
        finished_on: TODAY
    })
    .await
}

async fn lasted(person: &User, product: &Product, days: &[i64]) -> laravel::Result<()> {
    for days in days {
        finished(person, product, Some(TODAY.checked_sub(days.days())?)).await?;
    }
    Ok(())
}

async fn opened(person: &User, product: &Product, on: Date) -> laravel::Result<Bottle> {
    create!(Bottle {
        user: person,
        product: product,
        status: BottleStatus::Open,
        opened_on: on
    })
    .await
}

/// The chart for someone whose bottles lasted this many days.
async fn chart(app: &Application, days: &[i64]) -> laravel::Result<Value> {
    let person = User::factory().create().await?;
    lasted(&person, &Product::factory().approved().create().await?, days).await?;
    Ok(shown(app, &person, "bottle_life").await["chart"].clone())
}

#[laravel::test]
async fn story_7_5_matches_fixture(app: Application) -> laravel::Result<()> {
    let person = fixture_person(&app).await?;
    let life = shown(&app, &person, "bottle_life").await;
    assert_eq!(life["chart"], json!({ "median_days": 68, "bins": [1, 2, 1, 1, 1] }));
    assert_eq!(life["not_counted"], 1);
    let longest = &life["longest_open"];
    assert_eq!(longest["name"], "Cedar Wren");
    assert_eq!(longest["opened_on"], "2025-12-24");
    assert_eq!(longest["days"], 173);
    let cedar_wren = Product::query().filter(Product::name.eq("Cedar Wren")).first().await?;
    assert_eq!(longest["product_id"].as_u64(), cedar_wren.map(|product| product.id));
    Ok(())
}

#[laravel::test]
async fn story_7_5_median_and_bins(app: Application) -> laravel::Result<()> {
    let expected = json!({ "median_days": 45, "bins": [1, 1, 0, 1, 0] });
    assert_eq!(chart(&app, &[200, 20, 45]).await?, expected);
    Ok(())
}

#[laravel::test]
async fn story_7_5_each_range_starts_and_ends_on_its_day(app: Application) -> laravel::Result<()> {
    for (days, bins) in [
        ([0, 29, 29], [3, 0, 0, 0, 0]),
        ([30, 89, 89], [0, 3, 0, 0, 0]),
        ([90, 179, 179], [0, 0, 3, 0, 0]),
        ([180, 364, 364], [0, 0, 0, 3, 0]),
        ([365, 366, 2000], [0, 0, 0, 0, 3]),
    ] {
        assert_eq!(chart(&app, &days).await?["bins"], json!(bins), "{days:?}");
    }
    Ok(())
}

#[laravel::test]
async fn story_7_5_half_a_day_rounds_up(app: Application) -> laravel::Result<()> {
    for (days, median) in [
        ([1, 2, 3, 500], 3),
        ([1, 3, 4, 500], 4),
        ([1, 3, 5, 500], 4),
        ([0, 0, 1, 1], 1),
        ([0, 0, 0, 1], 0),
    ] {
        assert_eq!(chart(&app, &days).await?["median_days"], median, "{days:?}");
    }
    Ok(())
}

#[laravel::test]
async fn story_7_5_gifts_excluded(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    lasted(&person, &product, &[10, 20, 30]).await?;
    for _ in 0..2 {
        finished(&person, &product, None).await?;
    }
    let life = shown(&app, &person, "bottle_life").await;
    assert_eq!(life["not_counted"], 2);
    assert_eq!(life["chart"], json!({ "median_days": 20, "bins": [2, 1, 0, 0, 0] }));
    Ok(())
}

#[laravel::test]
async fn story_7_5_needs_3_with_both_dates(app: Application) -> laravel::Result<()> {
    set_today(&app, TODAY)?;
    let (person, product) = person_and_bourbon().await?;
    lasted(&person, &product, &[10, 20]).await?;
    finished(&person, &product, None).await?;
    create!(Bottle {
        user: &person,
        product: &product
    })
    .await?;
    opened(&person, &product, date(2026, 6, 5)).await?;
    let life = shown(&app, &person, "bottle_life").await;
    assert_eq!(life["chart"], Value::Null);
    assert_eq!(life["not_counted"], 1);
    assert_eq!(
        life["longest_open"],
        json!({ "product_id": product.id, "name": "Zinc Heron", "opened_on": "2026-06-05", "days": 10 })
    );

    lasted(&person, &product, &[30]).await?;
    let chart = &shown(&app, &person, "bottle_life").await["chart"];
    assert_eq!(chart, &json!({ "median_days": 20, "bins": [2, 1, 0, 0, 0] }));
    Ok(())
}

#[laravel::test]
async fn story_7_5_open_longest_is_the_first_opened_then_by_name(app: Application) -> laravel::Result<()> {
    set_today(&app, TODAY)?;
    let person = User::factory().create().await?;
    let [zinc, amber, later] = [bourbon("Zinc").await?, bourbon("Amber").await?, bourbon("Aa").await?];
    // A finished one was opened before all of them.
    lasted(&person, &later, &[900]).await?;
    opened(&person, &later, date(2026, 5, 2)).await?;
    opened(&person, &zinc, date(2026, 5, 1)).await?;
    let longest = async || shown(&app, &person, "bottle_life").await["longest_open"]["product_id"].clone();
    assert_eq!(longest().await, zinc.id);
    opened(&person, &amber, date(2026, 5, 1)).await?;
    assert_eq!(longest().await, amber.id);
    Ok(())
}

#[laravel::test]
async fn story_7_5_same_day_and_same_name_goes_by_id(app: Application) -> laravel::Result<()> {
    set_today(&app, TODAY)?;
    let person = User::factory().create().await?;
    let [first, second] = [bourbon("Zinc").await?, bourbon("Zinc").await?];
    opened(&person, &second, date(2026, 5, 1)).await?;
    opened(&person, &first, date(2026, 5, 1)).await?;
    let life = shown(&app, &person, "bottle_life").await;
    assert_eq!(life["longest_open"]["product_id"], first.id);
    Ok(())
}

/// Someone's own today can be a day ahead of the server's.
#[laravel::test]
async fn story_7_5_opened_tomorrow_is_0_days(app: Application) -> laravel::Result<()> {
    set_today(&app, TODAY)?;
    let (person, product) = person_and_bourbon().await?;
    opened(&person, &product, date(2026, 6, 16)).await?;
    let life = shown(&app, &person, "bottle_life").await;
    assert_eq!(life["longest_open"]["days"], 0);
    assert_eq!(life["longest_open"]["opened_on"], "2026-06-16");
    Ok(())
}

#[laravel::test]
async fn sec_7_5_only_my_bottles(app: Application) -> laravel::Result<()> {
    set_today(&app, TODAY)?;
    let (person, product) = person_and_bourbon().await?;
    let other = User::factory().create().await?;
    lasted(&person, &product, &[10, 20]).await?;
    opened(&person, &product, date(2026, 6, 1)).await?;
    lasted(&other, &product, &[400, 500, 600]).await?;
    finished(&other, &product, None).await?;
    opened(&other, &product, date(2025, 1, 1)).await?;
    let life = shown(&app, &person, "bottle_life").await;
    assert_eq!(life["chart"], Value::Null);
    assert_eq!(life["not_counted"], 0);
    assert_eq!(life["longest_open"]["opened_on"], "2026-06-01");

    lasted(&person, &product, &[30]).await?;
    let chart = &shown(&app, &person, "bottle_life").await["chart"];
    assert_eq!(chart, &json!({ "median_days": 20, "bins": [2, 1, 0, 0, 0] }));
    Ok(())
}

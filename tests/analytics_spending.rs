//! What someone spent in each of the last 12 months (story 7.2).

mod common;

use app::models::{Bottle, BottleStatus, Product, User};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::{Date, date};
use serde_json::{Value, json};

use common::analytics::{bought, fixture_person, set_today, shown};
use common::person_and_bourbon;

const TODAY: Date = date(2026, 6, 15);
const MARCH: Date = date(2026, 3, 7);
const NOVEMBER: Date = date(2025, 11, 7);

/// The months with bottles in them: which one, what was spent, and how many.
fn filled(spending: &Value) -> Vec<(&str, &str, i64)> {
    let months = spending["chart"]["months"].as_array().unwrap();
    assert_eq!(months.len(), 12);
    let all = months.iter().map(|month| {
        (
            month["month"].as_str().unwrap(),
            month["spent"].as_str().unwrap(),
            month["bottles"].as_i64().unwrap(),
        )
    });
    let (filled, empty): (Vec<_>, Vec<_>) = all.partition(|(_, _, bottles)| *bottles > 0);
    assert!(empty.iter().all(|(_, spent, _)| *spent == "0.00"), "{empty:?}");
    filled
}

async fn buy(person: &User, product: &Product, bottles: &[(&str, Date)]) -> laravel::Result<()> {
    for (price, on) in bottles {
        bought(person, product, Some(price), Some(*on)).await?;
    }
    Ok(())
}

#[laravel::test]
async fn story_7_2_matches_fixture(app: Application) -> laravel::Result<()> {
    let person = fixture_person(&app).await?;
    let months = [
        ("2025-07-01", "0.00", 0),
        ("2025-08-01", "50.00", 2),
        ("2025-09-01", "110.00", 1),
        ("2025-10-01", "0.00", 0),
        ("2025-11-01", "100.00", 2),
        ("2025-12-01", "35.00", 2),
        ("2026-01-01", "50.00", 1),
        ("2026-02-01", "0.00", 0),
        ("2026-03-01", "120.00", 2),
        ("2026-04-01", "0.00", 0),
        ("2026-05-01", "20.00", 1),
        ("2026-06-01", "0.00", 0),
    ]
    .map(|(month, spent, bottles)| json!({ "month": month, "spent": spent, "bottles": bottles }));
    let expected = json!({ "chart": { "months": months, "highest": 8 }, "not_counted": 5 });
    assert_eq!(shown(&app, &person, "spending").await, expected);
    Ok(())
}

#[laravel::test]
async fn story_7_2_adds_up_each_month(app: Application) -> laravel::Result<()> {
    set_today(&app, TODAY)?;
    let (person, product) = person_and_bourbon().await?;
    let bottles = [("45", MARCH), ("60", NOVEMBER), ("90.25", date(2025, 11, 30))];
    buy(&person, &product, &bottles).await?;

    let spending = shown(&app, &person, "spending").await;
    let expected = [("2025-11-01", "150.25", 2), ("2026-03-01", "45.00", 1)];
    assert_eq!(filled(&spending), expected);
    assert_eq!(spending["chart"]["highest"], 4);
    assert_eq!(spending["not_counted"], 0);
    Ok(())
}

#[laravel::test]
async fn story_7_2_finished_bottles_count(app: Application) -> laravel::Result<()> {
    set_today(&app, TODAY)?;
    let (person, product) = person_and_bourbon().await?;
    buy(&person, &product, &[("45", NOVEMBER)]).await?;
    for status in [BottleStatus::Open, BottleStatus::Finished] {
        let finished_on = (status == BottleStatus::Finished).then_some(TODAY);
        create!(Bottle {
            user: &person,
            product: &product,
            price: Decimal::from(30),
            purchase_date: MARCH,
            status: status,
            opened_on: MARCH,
            finished_on: finished_on
        })
        .await?;
    }
    let spending = shown(&app, &person, "spending").await;
    let expected = [("2025-11-01", "45.00", 1), ("2026-03-01", "60.00", 2)];
    assert_eq!(filled(&spending), expected);
    Ok(())
}

#[laravel::test]
async fn story_7_2_empty_state(app: Application) -> laravel::Result<()> {
    set_today(&app, TODAY)?;
    let (person, product) = person_and_bourbon().await?;
    // Two in the same month, and others that don't count: older, not priced, and not dated.
    buy(
        &person,
        &product,
        &[("45", MARCH), ("60", MARCH), ("50", date(2025, 6, 30))],
    )
    .await?;
    bought(&person, &product, None, Some(NOVEMBER)).await?;
    bought(&person, &product, Some("70"), None).await?;
    let nothing = json!({ "chart": null, "not_counted": 2 });
    assert_eq!(shown(&app, &person, "spending").await, nothing);

    buy(&person, &product, &[("0", NOVEMBER)]).await?;
    let spending = shown(&app, &person, "spending").await;
    let expected = [("2025-11-01", "0.00", 1), ("2026-03-01", "105.00", 2)];
    assert_eq!(filled(&spending), expected);
    Ok(())
}

#[laravel::test]
async fn story_7_2_this_month_and_the_11_before(app: Application) -> laravel::Result<()> {
    set_today(&app, TODAY)?;
    let (person, product) = person_and_bourbon().await?;
    let bottles = [
        ("1", date(2025, 6, 30)),
        ("2", date(2025, 7, 1)),
        ("4", date(2025, 7, 31)),
        ("8", date(2026, 6, 1)),
        ("16", date(2026, 6, 30)),
        ("32", date(2026, 7, 1)),
    ];
    buy(&person, &product, &bottles).await?;

    let spending = shown(&app, &person, "spending").await;
    let expected = [("2025-07-01", "6.00", 2), ("2026-06-01", "24.00", 2)];
    assert_eq!(filled(&spending), expected);
    // Nothing is missing from the two that aren't on the chart.
    assert_eq!(spending["not_counted"], 0);

    // The last day of a month, with a shorter month among the 12.
    set_today(&app, date(2026, 7, 31))?;
    let spending = shown(&app, &person, "spending").await;
    let expected = [("2026-06-01", "24.00", 2), ("2026-07-01", "32.00", 1)];
    assert_eq!(filled(&spending), expected);
    Ok(())
}

#[laravel::test]
async fn story_7_2_highest_is_the_latest_at_a_tie(app: Application) -> laravel::Result<()> {
    set_today(&app, TODAY)?;
    let (person, product) = person_and_bourbon().await?;
    let bottles = [("60", NOVEMBER), ("35", MARCH), ("25", MARCH), ("59.99", TODAY)];
    buy(&person, &product, &bottles).await?;
    let spending = shown(&app, &person, "spending").await;
    assert_eq!(spending["chart"]["highest"], 8);
    Ok(())
}

#[laravel::test]
async fn story_7_2_no_highest_when_everything_was_free(app: Application) -> laravel::Result<()> {
    set_today(&app, TODAY)?;
    let (person, product) = person_and_bourbon().await?;
    buy(&person, &product, &[("0", NOVEMBER), ("0", MARCH)]).await?;
    let spending = shown(&app, &person, "spending").await;
    assert_eq!(filled(&spending).len(), 2);
    assert_eq!(spending["chart"]["highest"], Value::Null);

    buy(&person, &product, &[("0.01", NOVEMBER)]).await?;
    let spending = shown(&app, &person, "spending").await;
    assert_eq!(spending["chart"]["highest"], 4);
    Ok(())
}

#[laravel::test]
async fn story_7_2_without_a_price_or_date_is_not_counted(app: Application) -> laravel::Result<()> {
    set_today(&app, TODAY)?;
    let (person, product) = person_and_bourbon().await?;
    buy(&person, &product, &[("45", NOVEMBER), ("60", MARCH)]).await?;
    let before = shown(&app, &person, "spending").await;
    assert_eq!(before["not_counted"], 0);

    // No price, whether it's from these 12 months or not, no date, and neither.
    bought(&person, &product, None, Some(MARCH)).await?;
    bought(&person, &product, None, Some(date(2020, 3, 7))).await?;
    bought(&person, &product, Some("500"), None).await?;
    bought(&person, &product, None, None).await?;
    let after = shown(&app, &person, "spending").await;
    assert_eq!(after["not_counted"], 4);
    assert_eq!(after["chart"], before["chart"]);
    Ok(())
}

#[laravel::test]
async fn story_7_2_only_my_bottles(app: Application) -> laravel::Result<()> {
    set_today(&app, TODAY)?;
    let (person, product) = person_and_bourbon().await?;
    let other = User::factory().create().await?;
    buy(&other, &product, &[("500", NOVEMBER), ("300", MARCH), ("10", TODAY)]).await?;
    bought(&other, &product, None, None).await?;
    let nothing = json!({ "chart": null, "not_counted": 0 });
    assert_eq!(shown(&app, &person, "spending").await, nothing);

    buy(&person, &product, &[("45", NOVEMBER), ("60", MARCH)]).await?;
    let spending = shown(&app, &person, "spending").await;
    let expected = [("2025-11-01", "45.00", 1), ("2026-03-01", "60.00", 1)];
    assert_eq!(filled(&spending), expected);
    assert_eq!(spending["not_counted"], 0);
    Ok(())
}

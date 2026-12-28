//! What kinds of whiskey fill the shelf (story 7.7).

mod common;

use app::models::{Bottle, BottleStatus, Product, Style, User};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::civil::date;
use serde_json::{Value, json};

use common::analytics::{bought, fixture_person, shown};

async fn whiskey(styles: &[Style]) -> laravel::Result<Product> {
    create!(Product::factory() { styles: styles.to_vec() }).await
}

async fn add(person: &User, whiskeys: &[&Product]) -> laravel::Result<()> {
    for whiskey in whiskeys {
        bought(person, whiskey, None, None).await?;
    }
    Ok(())
}

/// Style and number of bottles. Those with the same number are by code name here, because the page orders them.
fn counts(styles: &Value) -> Vec<(&str, i64)> {
    let bars = styles["chart"].as_array().unwrap().iter();
    let mut counts: Vec<_> = bars
        .map(|bar| (bar["style"].as_str().unwrap(), bar["bottles"].as_i64().unwrap()))
        .collect();
    assert!(counts.is_sorted_by(|one, next| one.1 >= next.1), "{counts:?}");
    counts.sort_by_key(|(style, bottles)| (-bottles, *style));
    counts
}

#[laravel::test]
async fn story_7_7_matches_fixture(app: Application) -> laravel::Result<()> {
    let person = fixture_person(&app).await?;
    let styles = shown(&app, &person, "styles").await;
    let expected = [
        ("bourbon", 9),
        ("wheated", 4),
        ("bottled_in_bond", 2),
        ("cask_strength", 2),
        ("high_rye", 2),
        ("small_batch", 2),
        ("single_barrel", 1),
    ];
    assert_eq!(counts(&styles), expected);
    assert_eq!((&styles["counted"], &styles["not_counted"]), (&json!(9), &json!(1)));
    Ok(())
}

#[laravel::test]
async fn story_7_7_multi_style_counts_once_each(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let both = whiskey(&[Style::Wheated, Style::BottledInBond]).await?;
    let wheated = whiskey(&[Style::Wheated]).await?;
    let high_rye = whiskey(&[Style::HighRye]).await?;
    add(&person, &[&both, &wheated, &high_rye]).await?;

    let styles = shown(&app, &person, "styles").await;
    assert_eq!(
        counts(&styles),
        [("wheated", 2), ("bottled_in_bond", 1), ("high_rye", 1)]
    );
    assert_eq!((&styles["counted"], &styles["not_counted"]), (&json!(3), &json!(0)));
    Ok(())
}

#[laravel::test]
async fn story_7_7_starts_with_3_bottles_on_the_shelf(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let irish = whiskey(&[Style::Irish]).await?;
    let unknown = whiskey(&[]).await?;
    for whiskey in [&irish, &unknown] {
        create!(Bottle {
            user: &person,
            product: whiskey,
            status: BottleStatus::Finished,
            finished_on: date(2026, 3, 7)
        })
        .await?;
    }
    add(&person, &[&irish, &unknown]).await?;
    let nothing = json!({ "chart": null, "counted": 1, "not_counted": 1 });
    assert_eq!(shown(&app, &person, "styles").await, nothing);

    // Two bottles of the same whiskey are two, and an open one is on the shelf too.
    create!(Bottle {
        user: &person,
        product: &irish,
        status: BottleStatus::Open,
        opened_on: date(2026, 3, 7)
    })
    .await?;
    let styles = shown(&app, &person, "styles").await;
    assert_eq!(counts(&styles), [("irish", 2)]);
    assert_eq!((&styles["counted"], &styles["not_counted"]), (&json!(2), &json!(1)));
    Ok(())
}

#[laravel::test]
async fn story_7_7_nothing_to_draw_without_any_style(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let unknown = whiskey(&[]).await?;
    add(&person, &[&unknown, &unknown, &unknown]).await?;
    let nothing = json!({ "chart": null, "counted": 0, "not_counted": 3 });
    assert_eq!(shown(&app, &person, "styles").await, nothing);
    Ok(())
}

#[laravel::test]
async fn story_7_7_only_my_bottles(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let other = User::factory().create().await?;
    let wheated = whiskey(&[Style::Wheated]).await?;
    let unknown = whiskey(&[]).await?;
    add(&other, &[&wheated, &wheated, &wheated, &unknown]).await?;
    add(&person, &[&wheated, &wheated]).await?;
    let nothing = json!({ "chart": null, "counted": 2, "not_counted": 0 });
    assert_eq!(shown(&app, &person, "styles").await, nothing);

    add(&person, &[&wheated]).await?;
    let styles = shown(&app, &person, "styles").await;
    assert_eq!(counts(&styles), [("wheated", 3)]);
    assert_eq!((&styles["counted"], &styles["not_counted"]), (&json!(3), &json!(0)));
    Ok(())
}

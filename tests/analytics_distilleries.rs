//! Whose whiskey fills the shelf (story 7.10).

mod common;

use app::models::User;
use laravel::prelude::*;
use laravel::time::civil::{Date, date};
use serde_json::{Value, json};

use common::analytics::{finished, fixture_person, from, open, own, rated, shown};

const DAY: Date = date(2026, 3, 7);

fn distillery(name: &str, bottles: i64, stars: Option<&str>) -> Value {
    json!({ "name": name, "bottles": bottles, "stars": stars })
}

async fn chart(app: &Application, person: &User) -> Value {
    shown(app, person, "distilleries").await["chart"].clone()
}

#[laravel::test]
async fn story_7_10_matches_fixture(app: Application) -> laravel::Result<()> {
    let person = fixture_person(&app).await?;
    let expected = json!({
        "distilleries": [
            distillery("Quill Hollow", 6, Some("4.2")),
            distillery("Tern Rock", 3, Some("3.5")),
        ],
        "tied": 1,
        "bought_in": { "bottles": 1, "stars": "3.3" },
    });
    assert_eq!(chart(&app, &person).await, expected);
    Ok(())
}

#[laravel::test]
async fn story_7_10_starts_with_3_bottles_on_the_shelf(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let mill = from("Far Mill").await?;
    own(&person, &mill, 1).await?;
    open(&person, &mill).await?;
    finished(&person, &mill).await?;
    assert_eq!(chart(&app, &person).await, Value::Null);

    own(&person, &from("sourced (MGP)").await?, 1).await?;
    let expected = json!({
        "distilleries": [distillery("Far Mill", 2, None)],
        "tied": 1,
        "bought_in": { "bottles": 1, "stars": null },
    });
    assert_eq!(chart(&app, &person).await, expected);
    Ok(())
}

#[laravel::test]
async fn story_7_10_capitals_do_not_make_it_different(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    for (name, bottles) in [("FAR MILL", 1), ("Far Mill", 2), ("SOURCED (Ohio)", 1), ("Sourced", 1)] {
        own(&person, &from(name).await?, bottles).await?;
    }
    let shown = chart(&app, &person).await;
    // Written the way most of the bottles have it.
    assert_eq!(shown["distilleries"], json!([distillery("Far Mill", 3, None)]));
    assert_eq!(shown["bought_in"]["bottles"], 2);
    Ok(())
}

#[laravel::test]
async fn story_7_10_ratings_count_for_whiskeys_that_are_gone(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let [here, gone, never_had] = [
        from("Far Mill").await?,
        from("Far Mill").await?,
        from("Tin Shed").await?,
    ];
    own(&person, &here, 3).await?;
    finished(&person, &gone).await?;
    // Every rating counts once: 4 of them, not 2 whiskeys. 3.25 rounds up.
    for (product, stars) in [
        (&here, "4"),
        (&gone, "3"),
        (&gone, "3"),
        (&gone, "3"),
        (&never_had, "5"),
    ] {
        rated(&person, product, stars, DAY).await?;
    }
    let expected = json!([distillery("Far Mill", 3, Some("3.3"))]);
    assert_eq!(chart(&app, &person).await["distilleries"], expected);
    Ok(())
}

#[laravel::test]
async fn story_7_10_the_top_8_then_by_name_with_the_bought_in_ones_apart(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    for name in ["J", "I", "h", "G", "F", "E", "D", "C", "B", "A"] {
        own(&person, &from(&format!("{name} Mill")).await?, 1).await?;
    }
    own(&person, &from("sourced (Kentucky)").await?, 4).await?;
    let shown = chart(&app, &person).await;
    let names: Vec<_> = shown["distilleries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| &one["name"])
        .collect();
    let first_8 = [
        "A Mill", "B Mill", "C Mill", "D Mill", "E Mill", "F Mill", "G Mill", "h Mill",
    ];
    assert_eq!(names, first_8);
    // Also those that don't fit.
    assert_eq!(shown["tied"], 10);
    assert_eq!(shown["bought_in"]["bottles"], 4);

    own(&person, &from("Z Mill").await?, 2).await?;
    let shown = chart(&app, &person).await;
    assert_eq!(shown["distilleries"][0], distillery("Z Mill", 2, None));
    assert_eq!(shown["tied"], 1);
    Ok(())
}

#[laravel::test]
async fn story_7_10_nothing_but_bought_in(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    own(&person, &from("sourced (MGP)").await?, 3).await?;
    let expected = json!({ "distilleries": [], "tied": 0, "bought_in": { "bottles": 3, "stars": null } });
    assert_eq!(chart(&app, &person).await, expected);
    Ok(())
}

#[laravel::test]
async fn sec_7_10_only_my_bottles_and_ratings(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let other = User::factory().create().await?;
    let mill = from("Far Mill").await?;
    own(&person, &mill, 2).await?;
    own(&other, &mill, 5).await?;
    rated(&other, &mill, "5", DAY).await?;
    own(&other, &from("sourced (MGP)").await?, 1).await?;
    assert_eq!(chart(&app, &person).await, Value::Null);

    own(&person, &mill, 1).await?;
    let expected = json!({ "distilleries": [distillery("Far Mill", 3, None)], "tied": 1, "bought_in": null });
    assert_eq!(chart(&app, &person).await, expected);
    Ok(())
}

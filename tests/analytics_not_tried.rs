//! What's on the shelf and not rated yet (story 7.9).

mod common;

use app::models::User;
use laravel::prelude::*;
use laravel::time::civil::{Date, date};
use serde_json::{Value, json};

use common::analytics::{finished, fixture_person, listed, open, own, rated, shown};
use common::photos::add_photo;
use common::{add_one, bourbon, person_and_bourbon};

const DAY: Date = date(2026, 3, 7);

#[laravel::test]
async fn story_7_9_matches_fixture(app: Application) -> laravel::Result<()> {
    let person = fixture_person(&app).await?;
    let expected = json!({ "whiskeys": [], "total": 0, "on_shelf": 6 });
    assert_eq!(shown(&app, &person, "not_tried").await, expected);
    Ok(())
}

#[laravel::test]
async fn story_7_9_open_ones_first_then_by_name(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    for name in ["zinc", "Birch", "Amber"] {
        own(&person, &bourbon(name).await?, 1).await?;
    }
    for name in ["Yarrow", "Cedar"] {
        let product = bourbon(name).await?;
        open(&person, &product).await?;
        // A second bottle, which doesn't make it a second whiskey.
        own(&person, &product, 1).await?;
    }
    let tried = bourbon("Aa Tried").await?;
    open(&person, &tried).await?;
    rated(&person, &tried, "0.5", DAY).await?;

    assert_eq!(
        listed(&app, &person, "not_tried").await,
        ["Cedar", "Yarrow", "Amber", "Birch", "zinc"]
    );
    let list = shown(&app, &person, "not_tried").await;
    let open: Vec<_> = list["whiskeys"]
        .as_array()
        .unwrap()
        .iter()
        .map(|line| &line["is_open"])
        .collect();
    assert_eq!(open, [true, true, false, false, false]);
    assert_eq!((&list["total"], &list["on_shelf"]), (&json!(5), &json!(6)));
    Ok(())
}

#[laravel::test]
async fn story_7_9_finished_bottles_are_not_on_the_shelf(app: Application) -> laravel::Result<()> {
    let (person, heron) = person_and_bourbon().await?;
    finished(&person, &heron).await?;
    let expected = json!({ "whiskeys": [], "total": 0, "on_shelf": 0 });
    assert_eq!(shown(&app, &person, "not_tried").await, expected);
    Ok(())
}

#[laravel::test]
async fn story_7_9_the_first_10_and_how_many_there_are(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    for number in 10..22 {
        own(&person, &bourbon(&format!("Heron {number}")).await?, 1).await?;
    }
    let names = listed(&app, &person, "not_tried").await;
    assert_eq!(names.len(), 10);
    assert_eq!((names[0].as_str(), names[9].as_str()), ("Heron 10", "Heron 19"));
    let list = shown(&app, &person, "not_tried").await;
    assert_eq!((&list["total"], &list["on_shelf"]), (&json!(12), &json!(12)));
    Ok(())
}

#[laravel::test]
async fn sec_7_9_only_my_bottles_and_ratings(app: Application) -> laravel::Result<()> {
    let (person, heron) = person_and_bourbon().await?;
    let other = User::factory().create().await?;
    open(&other, &heron).await?;
    rated(&other, &heron, "5", DAY).await?;
    assert_eq!(shown(&app, &person, "not_tried").await["on_shelf"], 0);

    own(&person, &heron, 1).await?;
    let expected = json!({ "whiskeys": [{ "id": heron.id, "is_open": false }], "total": 1, "on_shelf": 1 });
    assert_eq!(shown(&app, &person, "not_tried").await, expected);
    Ok(())
}

#[laravel::test]
async fn sec_7_9_only_my_own_photo(app: Application) -> laravel::Result<()> {
    let (person, heron) = person_and_bourbon().await?;
    let other = User::factory().create().await?;
    add_photo(&other, &add_one(&other, &heron).await?).await?;
    let bottle = add_one(&person, &heron).await?;
    let url = async || shown(&app, &person, "whiskeys").await[heron.id.to_string()]["my_photo_url"].clone();
    assert_eq!(url().await, Value::Null);

    let photo = add_photo(&person, &bottle).await?;
    assert!(url().await.as_str().unwrap().contains(&photo.name));
    Ok(())
}

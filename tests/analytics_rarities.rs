//! How hard to find the bottles on the shelf are (story 7.11).

mod common;

use app::models::{Availability, Bottle, Product, Release, User};
use laravel::model::create;
use laravel::prelude::*;
use serde_json::json;

use common::analytics::{finished, fixture_person, open, own, shown};

async fn whiskey(availability: Availability) -> laravel::Result<Product> {
    create!(Product::factory().approved() { availability: availability }).await
}

#[laravel::test]
async fn story_7_11_matches_fixture(app: Application) -> laravel::Result<()> {
    let person = fixture_person(&app).await?;
    let expected = json!({ "chart": [1, 2, 3, 3, 0], "not_counted": 1 });
    assert_eq!(shown(&app, &person, "rarities").await, expected);
    Ok(())
}

#[laravel::test]
async fn story_7_11_each_rarity_has_its_place(app: Application) -> laravel::Result<()> {
    use Availability::{Allocated, Discontinued, Everyday, Limited, Wide};
    let person = User::factory().create().await?;
    for (place, availability) in [Everyday, Wide, Limited, Allocated, Discontinued]
        .into_iter()
        .enumerate()
    {
        own(&person, &whiskey(availability).await?, place + 1).await?;
    }
    let expected = json!({ "chart": [1, 2, 3, 4, 5], "not_counted": 0 });
    assert_eq!(shown(&app, &person, "rarities").await, expected);
    Ok(())
}

#[laravel::test]
async fn story_7_11_release_rarity_overrides(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let product = whiskey(Availability::Everyday).await?;
    own(&person, &product, 1).await?;
    for availability in [Some(Availability::Discontinued), None] {
        let release = create!(Release::factory() { product: &product, availability: availability }).await?;
        create!(Bottle {
            user: &person,
            product: &product,
            release: &release
        })
        .await?;
    }
    let expected = json!({ "chart": [2, 0, 0, 0, 1], "not_counted": 0 });
    assert_eq!(shown(&app, &person, "rarities").await, expected);
    Ok(())
}

#[laravel::test]
async fn story_7_11_starts_with_3_bottles_on_the_shelf(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let rare = whiskey(Availability::Limited).await?;
    let unknown = Product::factory().create().await?;
    finished(&person, &rare).await?;
    finished(&person, &unknown).await?;
    own(&person, &unknown, 1).await?;
    open(&person, &rare).await?;
    let nothing = json!({ "chart": null, "not_counted": 1 });
    assert_eq!(shown(&app, &person, "rarities").await, nothing);

    own(&person, &rare, 1).await?;
    let expected = json!({ "chart": [0, 0, 2, 0, 0], "not_counted": 1 });
    assert_eq!(shown(&app, &person, "rarities").await, expected);
    Ok(())
}

#[laravel::test]
async fn story_7_11_nothing_to_draw_without_any_rarity(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    own(&person, &Product::factory().create().await?, 3).await?;
    let nothing = json!({ "chart": null, "not_counted": 3 });
    assert_eq!(shown(&app, &person, "rarities").await, nothing);
    Ok(())
}

#[laravel::test]
async fn sec_7_11_only_my_bottles(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let other = User::factory().create().await?;
    let rare = whiskey(Availability::Limited).await?;
    own(&other, &rare, 4).await?;
    own(&other, &Product::factory().create().await?, 1).await?;
    own(&person, &rare, 2).await?;
    let nothing = json!({ "chart": null, "not_counted": 0 });
    assert_eq!(shown(&app, &person, "rarities").await, nothing);

    own(&person, &rare, 1).await?;
    let expected = json!({ "chart": [0, 0, 3, 0, 0], "not_counted": 0 });
    assert_eq!(shown(&app, &person, "rarities").await, expected);
    Ok(())
}

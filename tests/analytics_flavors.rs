//! What someone's favorites taste like, on the stats page (story 7.4).

mod common;

use app::models::{FlavorTag, Product, User};
use laravel::prelude::*;
use laravel::time::civil::date;
use serde_json::{Value, json};

use common::analytics::{fixture_person, rated, shown};
use common::bourbon;

async fn tasted(person: &User, product: &Product, stars: &str, flavors: &[&str]) -> laravel::Result<()> {
    let tasting = rated(person, product, stars, date(2026, 3, 8)).await?;
    let mut ids = Vec::new();
    for name in flavors {
        let tag = FlavorTag::query()
            .filter(FlavorTag::name.eq(*name))
            .first_or_fail()
            .await?;
        ids.push(tag.id);
    }
    tasting.flavor_tags().sync(&ids).await?;
    Ok(())
}

async fn flavors(app: &Application, person: &User) -> Value {
    shown(app, person, "flavors").await
}

fn flavor(name: &str, tastings: u64, percent: u64) -> Value {
    json!({ "name": name, "tastings": tastings, "percent": percent })
}

#[laravel::test]
async fn story_7_4_matches_fixture(app: Application) -> laravel::Result<()> {
    let person = fixture_person(&app).await?;
    let chart = [
        flavor("Caramel", 4, 57),
        flavor("Honey", 2, 29),
        flavor("Oak", 2, 29),
        flavor("Vanilla", 2, 29),
        flavor("Apple", 1, 14),
        flavor("Cherry", 1, 14),
        flavor("Leather", 1, 14),
        flavor("Nuts", 1, 14),
    ];
    assert_eq!(
        flavors(&app, &person).await,
        json!({ "chart": chart, "loved": 7, "tagged": 6 })
    );
    Ok(())
}

#[laravel::test]
async fn story_7_4_share_of_the_loved_tastings(app: Application) -> laravel::Result<()> {
    let (person, heron) = (User::factory().create().await?, bourbon("Zinc Heron").await?);
    for tag in ["Cherry", "Caramel", "Caramel", "Caramel"] {
        tasted(&person, &heron, "4.5", &[tag]).await?;
    }
    assert_eq!(
        flavors(&app, &person).await,
        json!({ "chart": [flavor("Caramel", 3, 75), flavor("Cherry", 1, 25)], "loved": 4, "tagged": 4 })
    );
    Ok(())
}

#[laravel::test]
async fn story_7_4_untagged_stay_in_denominator(app: Application) -> laravel::Result<()> {
    let (person, heron) = (User::factory().create().await?, bourbon("Zinc Heron").await?);
    for tags in [&["Oak", "Caramel"][..], &["Caramel"], &["Caramel"], &[], &[]] {
        tasted(&person, &heron, "5", tags).await?;
    }
    assert_eq!(
        flavors(&app, &person).await,
        json!({ "chart": [flavor("Caramel", 3, 60), flavor("Oak", 1, 20)], "loved": 5, "tagged": 3 })
    );
    Ok(())
}

#[laravel::test]
async fn story_7_4_three_tagged_favorites_are_enough(app: Application) -> laravel::Result<()> {
    let (person, heron) = (User::factory().create().await?, bourbon("Zinc Heron").await?);
    for tags in [&["Oak", "Mint"][..], &["Oak"], &[], &[]] {
        tasted(&person, &heron, "4", tags).await?;
    }
    // Just below 4 stars, so it doesn't count, tags or not.
    tasted(&person, &heron, "3.5", &["Corn"]).await?;
    assert_eq!(
        flavors(&app, &person).await,
        json!({ "chart": null, "loved": 4, "tagged": 2 })
    );

    tasted(&person, &heron, "4", &["Oak"]).await?;
    assert_eq!(
        flavors(&app, &person).await,
        json!({ "chart": [flavor("Oak", 3, 60), flavor("Mint", 1, 20)], "loved": 5, "tagged": 3 })
    );
    Ok(())
}

#[laravel::test]
async fn story_7_4_at_most_eight_and_halves_round_up(app: Application) -> laravel::Result<()> {
    let (person, heron) = (User::factory().create().await?, bourbon("Zinc Heron").await?);
    let nine = [
        "Smoke", "Oak", "Nuts", "Mint", "Malt", "Corn", "Clove", "Cedar", "Apple",
    ];
    tasted(&person, &heron, "4", &nine).await?;
    tasted(&person, &heron, "4", &["Tobacco"]).await?;
    tasted(&person, &heron, "4", &["Tobacco"]).await?;
    for _ in 0..5 {
        tasted(&person, &heron, "4", &[]).await?;
    }
    // 1 of 8 is exactly 12.5%. The most used comes first, though its name is last.
    let mut chart = vec![flavor("Tobacco", 2, 25)];
    chart.extend(["Apple", "Cedar", "Clove", "Corn", "Malt", "Mint", "Nuts"].map(|name| flavor(name, 1, 13)));
    assert_eq!(
        flavors(&app, &person).await,
        json!({ "chart": chart, "loved": 8, "tagged": 3 })
    );
    Ok(())
}

#[laravel::test]
async fn sec_7_4_only_my_tastings(app: Application) -> laravel::Result<()> {
    let (me, other) = (User::factory().create().await?, User::factory().create().await?);
    let heron = bourbon("Zinc Heron").await?;
    for _ in 0..3 {
        tasted(&me, &heron, "4", &["Oak"]).await?;
        tasted(&other, &heron, "5", &["Honey", "Oak"]).await?;
        tasted(&other, &heron, "5", &[]).await?;
    }
    assert_eq!(
        flavors(&app, &me).await,
        json!({ "chart": [flavor("Oak", 3, 100)], "loved": 3, "tagged": 3 })
    );
    assert_eq!(
        flavors(&app, &other).await,
        json!({ "chart": [flavor("Honey", 3, 50), flavor("Oak", 3, 50)], "loved": 6, "tagged": 3 })
    );
    Ok(())
}

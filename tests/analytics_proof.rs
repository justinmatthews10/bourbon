//! How strong the bottles on the shelf are, and which range someone rates best (story 7.6).

mod common;

use app::models::{Bottle, BottleStatus, Product, Release, Tasting, User};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::{Date, date};
use serde_json::{Value, json};

use common::analytics::{fixture_person, rated, shown};

const DAY: Date = date(2026, 3, 7);

async fn whiskey(proof: &str) -> laravel::Result<Product> {
    create!(Product::factory().approved() { proof: proof.parse::<Decimal>()? }).await
}

/// `None` for a release that doesn't say its own.
async fn release(product: &Product, proof: Option<&str>) -> laravel::Result<Release> {
    let proof = proof.map(str::parse::<Decimal>).transpose()?;
    create!(Release::factory() { product: product, proof: proof }).await
}

/// One sealed bottle of a whiskey of each of these proofs.
async fn own(person: &User, proofs: &[&str]) -> laravel::Result<()> {
    for proof in proofs {
        create!(Bottle {
            user: person,
            product: whiskey(proof).await?
        })
        .await?;
    }
    Ok(())
}

async fn rate(person: &User, proof: &str, stars: &[&str]) -> laravel::Result<()> {
    let product = whiskey(proof).await?;
    for stars in stars {
        rated(person, &product, stars, DAY).await?;
    }
    Ok(())
}

/// Someone with 5 bottles, all under 90 proof.
async fn owner() -> laravel::Result<User> {
    let person = User::factory().create().await?;
    own(&person, &["80"; 5]).await?;
    Ok(person)
}

async fn chart(app: &Application, person: &User) -> Value {
    shown(app, person, "proof").await["chart"].clone()
}

#[laravel::test]
async fn story_7_6_matches_fixture(app: Application) -> laravel::Result<()> {
    let person = fixture_person(&app).await?;
    let expected = json!({ "bins": [0, 3, 3, 1, 3, 0], "best_rated": { "bin": 2, "stars": "4.3" } });
    assert_eq!(chart(&app, &person).await, expected);
    Ok(())
}

#[laravel::test]
async fn story_7_6_counts_bottles_per_range(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    own(&person, &["90", "100", "100", "107", "115", "125"]).await?;
    let expected = json!({ "bins": [0, 1, 3, 1, 1, 0], "best_rated": null });
    assert_eq!(chart(&app, &person).await, expected);
    Ok(())
}

#[laravel::test]
async fn story_7_6_each_range_starts_and_ends_at_its_proof(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    own(&person, &["89.99", "90", "99.95", "99.99", "100", "109.99"]).await?;
    own(&person, &["110", "119.99", "119.99", "119.99"]).await?;
    own(&person, &["120", "129.99", "129.99", "129.99", "129.99"]).await?;
    own(&person, &["130", "130", "130", "130", "130", "151"]).await?;
    assert_eq!(chart(&app, &person).await["bins"], json!([1, 3, 2, 4, 5, 6]));
    Ok(())
}

#[laravel::test]
async fn story_7_6_release_proof_overrides(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let product = whiskey("95").await?;
    let strong = release(&product, Some("131")).await?;
    let silent = release(&product, None).await?;
    own(&person, &["80", "80", "80"]).await?;
    for release in [&strong, &silent] {
        create!(Bottle {
            user: &person,
            product: &product,
            release: release
        })
        .await?;
        create!(Tasting {
            user: &person,
            product: &product,
            release: release,
            stars: Decimal::from(4),
            tasted_on: DAY
        })
        .await?;
    }
    let shown = chart(&app, &person).await;
    assert_eq!(shown["bins"], json!([3, 1, 0, 0, 0, 1]));
    // By the whiskey's own proof, both tastings would be in one range.
    assert_eq!(shown["best_rated"], Value::Null);

    create!(Tasting {
        user: &person,
        product: &product,
        release: &strong,
        stars: Decimal::from(4),
        tasted_on: DAY
    })
    .await?;
    let best = json!({ "bin": 5, "stars": "4.0" });
    assert_eq!(chart(&app, &person).await["best_rated"], best);
    Ok(())
}

#[laravel::test]
async fn story_7_6_sealed_and_open_bottles_count_from_5(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    own(&person, &["80", "80", "80"]).await?;
    let product = whiskey("90").await?;
    create!(Bottle {
        user: &person,
        product: &product,
        status: BottleStatus::Open,
        opened_on: DAY
    })
    .await?;
    create!(Bottle {
        user: &person,
        product: &product,
        status: BottleStatus::Finished,
        finished_on: DAY
    })
    .await?;
    rate(&person, "100", &["4", "4"]).await?;
    assert_eq!(chart(&app, &person).await, Value::Null);

    own(&person, &["80"]).await?;
    assert_eq!(chart(&app, &person).await["bins"], json!([4, 1, 0, 0, 0, 0]));
    Ok(())
}

#[laravel::test]
async fn story_7_6_best_range_needs_2_tastings(app: Application) -> laravel::Result<()> {
    let person = owner().await?;
    rate(&person, "115", &["5"]).await?;
    assert_eq!(chart(&app, &person).await["best_rated"], Value::Null);

    rate(&person, "95", &["2", "2.5"]).await?;
    // 2.25: half a tenth rounds up. No bottle on the shelf is in that range.
    let best = json!({ "bin": 1, "stars": "2.3" });
    assert_eq!(chart(&app, &person).await["best_rated"], best);
    Ok(())
}

#[laravel::test]
async fn story_7_6_best_range_compares_before_rounding(app: Application) -> laravel::Result<()> {
    let person = owner().await?;
    // 4.25 and 4.333…, both shown as 4.3. The lower one has more tastings and the lower proof.
    rate(&person, "95", &["4", "4", "4.5", "4.5"]).await?;
    rate(&person, "125", &["4", "4.5", "4.5"]).await?;
    let best = json!({ "bin": 4, "stars": "4.3" });
    assert_eq!(chart(&app, &person).await["best_rated"], best);
    Ok(())
}

#[laravel::test]
async fn story_7_6_a_tie_goes_to_more_tastings_then_the_lower_range(app: Application) -> laravel::Result<()> {
    let person = owner().await?;
    rate(&person, "115", &["4", "4"]).await?;
    rate(&person, "105", &["3.5", "4.5"]).await?;
    assert_eq!(chart(&app, &person).await["best_rated"]["bin"], 2);

    rate(&person, "135", &["4", "4", "4"]).await?;
    assert_eq!(chart(&app, &person).await["best_rated"]["bin"], 5);
    Ok(())
}

#[laravel::test]
async fn sec_7_6_only_my_bottles_and_tastings(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let other = User::factory().create().await?;
    let mut products = Vec::new();
    for proof in ["80", "95", "105", "115"] {
        products.push(whiskey(proof).await?);
    }
    for product in &products {
        create!(Bottle {
            user: &person,
            product: product
        })
        .await?;
        rated(&person, product, "3", DAY).await?;
        for _ in 0..2 {
            create!(Bottle {
                user: &other,
                product: product
            })
            .await?;
            rated(&other, product, "5", DAY).await?;
        }
    }
    assert_eq!(chart(&app, &person).await, Value::Null);

    create!(Bottle {
        user: &person,
        product: &products[0]
    })
    .await?;
    let expected = json!({ "bins": [2, 1, 1, 1, 0, 0], "best_rated": null });
    assert_eq!(chart(&app, &person).await, expected);
    Ok(())
}

/// 13 / 12 both times, which the database writes with more or fewer digits.
#[laravel::test]
async fn story_7_6_regression_the_same_average_of_more_tastings_is_a_tie(app: Application) -> laravel::Result<()> {
    let person = owner().await?;
    let six = ["1.5", "1", "1", "1", "1", "1"];
    rate(&person, "95", &six).await?;
    rate(&person, "115", &[six, six].concat()).await?;
    assert_eq!(chart(&app, &person).await["best_rated"]["bin"], 3);
    Ok(())
}

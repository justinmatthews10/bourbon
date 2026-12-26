use laravel::model::create;
use laravel::numeric::Decimal;
use serde_json::json;

use crate::models::{PriceRange, Product, ProductStatus, Style, Submission, User};

/// Made-up bourbons for the admin to review: one from each kind of sender, and one turned down. None is approved, so
/// nobody else sees them.
pub async fn seed() -> laravel::Result<()> {
    let demo = User::query()
        .filter(User::email.eq("demo@example.test"))
        .first_or_fail()
        .await?;

    let suggested = create!(Product {
        name: "Tin Weathervane Six",
        brand: "Tin Weathervane",
        distillery_name: "Made-Up Hollow Distillery",
        styles: vec![Style::StraightBourbon],
        proof: Decimal::from(94),
        age_years: 6_i16,
    })
    .await?;
    create!(Submission {
        product: &suggested,
        submitter: &demo,
        proposed: json!({ "name": "Tin Weathervane Six", "brand": "Tin Weathervane", "proof": "94", "age_years": "6" }),
        sources: vec!["https://tin-weathervane.example/six".to_owned()],
    })
    .await?;

    let drafted = create!(Product {
        name: "Moth and Ember Wheated",
        brand: "Moth and Ember",
        distillery_name: "sourced (Made-Up Grain Co.)",
        styles: vec![Style::Wheated, Style::SmallBatch],
        proof: Decimal::from(92),
        corn_percent: 70_i16,
        rye_percent: 0_i16,
        wheat_percent: 20_i16,
        barley_percent: 10_i16,
        price_range: PriceRange::Two,
        description: "A made-up bourbon for trying out the review queue.",
    })
    .await?;
    create!(Submission {
        product: &drafted,
        draft_file: "moth-and-ember-wheated.json",
        proposed: json!({ "name": "Moth and Ember Wheated", "brand": "Moth and Ember", "proof": 92, "age": "NAS" }),
        sources: vec!["https://moth-and-ember.example/wheated".to_owned()],
    })
    .await?;

    // Whoever sent it deleted their account. It breaks a label rule, so it can't be approved as it is.
    let nameless = create!(Product {
        name: "Nine Fence Posts Bonded",
        brand: "Nine Fence Posts",
        distillery_name: "Made-Up Ridge Distillery",
        styles: vec![Style::BottledInBond],
        proof: Decimal::from(98),
        age_years: 4_i16,
    })
    .await?;
    create!(Submission {
        product: &nameless,
        proposed: json!({ "name": "Nine Fence Posts Bonded", "brand": "Nine Fence Posts", "proof": "98" }),
    })
    .await?;

    let rejected = create!(Product {
        name: "Paper Canoe Maple",
        brand: "Paper Canoe",
        distillery_name: "Made-Up Hollow Distillery",
        proof: Decimal::from(70),
        status: ProductStatus::Rejected,
    })
    .await?;
    create!(Submission {
        product: &rejected,
        submitter: &demo,
        proposed: json!({ "name": "Paper Canoe Maple", "brand": "Paper Canoe", "proof": "70" }),
        rejection_reason: "This one has maple syrup added, so it isn't a bourbon.",
    })
    .await?;
    Ok(())
}

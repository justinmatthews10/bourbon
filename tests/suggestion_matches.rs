//! Sending a bourbon that may already be there, and how many one person can have waiting.

mod common;

use app::http::middleware::SHOWN_PERSON;
use app::models::{Product, ProductAlias, ProductStatus, User};
use common::{stored, suggest, suggested_by, suggestion};
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const FORM: &str = "/suggestions/create";

async fn person() -> laravel::Result<User> {
    User::factory().create().await
}

/// The page after sending, which is the form again when there are matches to show.
async fn send_and_follow(app: &Application, person: &User, changes: Value) -> TestResponse {
    app.post("/suggestions")
        .acting_as(person)
        .from(FORM)
        .header(SHOWN_PERSON, person.id.to_string())
        .header("content-type", "application/json")
        .body(suggestion(changes).to_string())
        .follow_redirects()
        .await
}

async fn all() -> laravel::Result<Vec<Product>> {
    Product::query().order_by(Product::id).get().await
}

async fn approved(name: &str, brand: &str) -> laravel::Result<Product> {
    create!(Product::factory().approved() { name: name, brand: brand }).await
}

async fn waiting(name: &str, brand: &str, sender: &User) -> laravel::Result<Product> {
    let product = create!(Product::factory() { name: name, brand: brand }).await?;
    suggested_by(sender, &product).await?;
    Ok(product)
}

#[laravel::test]
async fn story_2_5_a_likely_match_is_shown_first(app: Application) -> laravel::Result<()> {
    let person = person().await?;
    let found = approved("Zinc-Heron", "zinc heron").await?;

    let page = send_and_follow(&app, &person, json!({})).await;
    page.assert_ok().assert_inertia().component("Suggestions/Create").flash(
        "matches",
        json!([{ "id": found.id, "name": "Zinc-Heron", "brand": "zinc heron", "proof": "90", "age_years": null }]),
    );
    app.assert_database_count("products", 1).await;

    suggest(&app, &person, json!({ "different_from": [found.id] })).await;
    let products = all().await?;
    assert_eq!(products.len(), 2);
    assert_eq!(products[1].status, ProductStatus::Draft);
    Ok(())
}

/// The name can change after the matches were shown, and then match another one.
#[laravel::test]
async fn story_2_5_a_match_that_was_not_shown_yet_is_shown(app: Application) -> laravel::Result<()> {
    let person = person().await?;
    let shown = approved("Old Windmill", "Copper Lantern").await?;
    let new = approved("Zinc Heron", "Zinc Heron").await?;

    suggest(&app, &person, json!({ "different_from": [shown.id] }))
        .await
        .assert_redirect_to(FORM);
    app.assert_database_count("products", 2).await;

    suggest(&app, &person, json!({ "different_from": [shown.id, new.id] })).await;
    app.assert_database_count("products", 3).await;
    Ok(())
}

/// Someone else's suggestion must look exactly like no match at all.
#[laravel::test]
async fn sec_a_hidden_match_is_never_hinted_at(app: Application) -> laravel::Result<()> {
    let (sender, other) = (person().await?, person().await?);
    let hidden = waiting("Zinc Heron", "Zinc Heron", &other).await?;

    let page = send_and_follow(&app, &sender, json!({})).await;

    let products = all().await?;
    assert_eq!(products.len(), 2);
    let page = page.assert_ok().assert_inertia();
    page.component("Catalog/Show")
        .equals("product.id", products[1].id)
        .equals("status", "“Zinc Heron” is sent for review.")
        .flash("sent", products[1].id)
        .missing_flash("matches");
    assert_eq!(stored(&hidden).await?.updated_at, hidden.updated_at);
    Ok(())
}

#[laravel::test]
async fn story_2_5_sending_again_while_it_waits_adds_nothing(app: Application) -> laravel::Result<()> {
    let person = person().await?;
    suggest(&app, &person, json!({})).await;
    let first = all().await?[0].id;

    for changes in [
        json!({}),
        json!({ "name": "ZINC-HERON", "proof": "101" }),
        json!({ "different_from": [first] }),
    ] {
        suggest(&app, &person, changes)
            .await
            .assert_redirect_to(format!("/catalog/{first}"))
            .assert_session_has(
                "status",
                "You already sent this one, so nothing was added or changed. Your first version is the one we'll check.",
            );
    }
    app.assert_database_count("products", 1).await;
    app.assert_database_count("submissions", 1).await;
    Ok(())
}

#[laravel::test]
async fn story_2_5_another_name_or_a_rejected_one_can_be_sent(app: Application) -> laravel::Result<()> {
    let person = person().await?;
    let rejected = create!(Product::factory() {
        name: "Zinc Heron", brand: "Zinc Heron", status: ProductStatus::Rejected
    })
    .await?;
    suggested_by(&person, &rejected).await?;

    for changes in [
        json!({}),
        json!({ "name": "Zinc Heron 12" }),
        json!({ "brand": "Zinc" }),
    ] {
        suggest(&app, &person, changes).await;
    }
    app.assert_database_count("products", 4).await;
    Ok(())
}

/// An admin can add another name to an entry that waits. A different bourbon can still carry it.
#[laravel::test]
async fn story_2_5_your_own_suggestion_can_be_a_likely_match(app: Application) -> laravel::Result<()> {
    let person = person().await?;
    let mine = waiting("Zinc Heron Bonded", "Zinc Heron", &person).await?;
    create!(ProductAlias::factory() { product: &mine, name: "Zinc Heron" }).await?;

    send_and_follow(&app, &person, json!({}))
        .await
        .assert_inertia()
        .has_flash("matches");
    suggest(&app, &person, json!({ "different_from": [mine.id] })).await;
    app.assert_database_count("products", 2).await;
    Ok(())
}

#[laravel::test]
async fn story_2_5_at_most_20_wait_per_person(app: Application) -> laravel::Result<()> {
    let person = person().await?;
    for number in 1..20 {
        waiting(&format!("Zinc {number}"), "Zinc", &person).await?;
    }
    // None of these count.
    waiting("Zinc", "Zinc", &User::factory().create().await?).await?;
    suggested_by(&person, &approved("Tin", "Tin").await?).await?;

    suggest(&app, &person, json!({})).await.assert_session_missing("errors");
    app.assert_database_count("products", 22).await;

    suggest(&app, &person, json!({ "name": "Zinc Egret" }))
        .await
        .assert_redirect_to(FORM)
        .assert_session_has(
            "status",
            "You have 20 whiskeys waiting for review, the most at one time. This one wasn't sent. Try again when one has been checked.",
        );
    app.assert_database_count("products", 22).await;
    Ok(())
}

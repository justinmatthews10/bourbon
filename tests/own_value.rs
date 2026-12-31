//! What someone says one of their own bottles counts for (story 7.13). Nobody else ever sees it.

mod common;

use app::models::{Bottle, BottleStatus, Product, User};
use app::stash::{NewBottles, bottles};
use laravel::model::update;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use serde_json::{Value, json};

use common::{add_one, person_and_bourbon, send, suggest};

/// Saves the "Change this bottle" form with this own value.
async fn save(app: &Application, person: &User, bottle: &Bottle, own_value: &str) -> laravel::Result<TestResponse> {
    let path = format!("/bottles/{}", bottle.id);
    let version = serde_json::to_value(Bottle::find_or_fail(bottle.id).await?.updated_at)?;
    let form = json!({ "shown_version": version, "size_ml": "750", "own_value": own_value });
    Ok(send(app, person, ("PUT", &path), &format!("{path}/edit"), form).await)
}

async fn saved(bottle: &Bottle) -> laravel::Result<Option<String>> {
    let own_value = Bottle::find_or_fail(bottle.id).await?.own_value;
    Ok(own_value.map(|value| value.to_string()))
}

async fn one_bottle() -> laravel::Result<(User, Product, Bottle)> {
    let (person, product) = person_and_bourbon().await?;
    let bottle = add_one(&person, &product).await?;
    Ok((person, product, bottle))
}

#[laravel::test]
async fn story_7_13_own_value_on_the_bottles_page(app: Application) -> laravel::Result<()> {
    let (person, product, bottle) = one_bottle().await?;
    for (typed, expected) in [
        ("150", Some("150.00")),
        ("$1,200.50", Some("1200.50")),
        ("0", Some("0.00")),
        ("999999.99", Some("999999.99")),
        ("", None),
    ] {
        save(&app, &person, &bottle, typed)
            .await?
            .assert_redirect_to(format!("/catalog/{}", product.id))
            .assert_session_has("status", "The bottle is saved.");
        assert_eq!(saved(&bottle).await?.as_deref(), expected, "{typed}");
        app.get(format!("/bottles/{}/edit", bottle.id))
            .acting_as(&person)
            .await
            .assert_inertia()
            .equals("bottle.own_value", expected);
    }
    Ok(())
}

#[laravel::test]
async fn story_7_13_own_value_has_the_limits_of_a_price(app: Application) -> laravel::Result<()> {
    let (person, _, bottle) = one_bottle().await?;
    save(&app, &person, &bottle, "150").await?;
    for wrong in ["-1", "1000000", "45.505", "45,50", "a lot"] {
        save(&app, &person, &bottle, wrong)
            .await?
            .assert_invalid_messages(&[("own_value", "Enter an amount from 0 to 999,999.99, like 45.50.")]);
    }
    assert_eq!(saved(&bottle).await?.as_deref(), Some("150.00"));
    Ok(())
}

/// Sent twice, the form saves once. With another own value from an old page, nothing is saved.
#[laravel::test]
async fn story_7_13_own_value_from_an_old_page_is_refused(app: Application) -> laravel::Result<()> {
    let (person, _, bottle) = one_bottle().await?;
    let path = format!("/bottles/{}", bottle.id);
    let old = serde_json::to_value(bottle.updated_at)?;
    let form = |own_value: &str| json!({ "shown_version": old, "size_ml": "750", "own_value": own_value });
    app.travel(1.minutes());
    for _ in 0..2 {
        send(&app, &person, ("PUT", &path), "/shelf", form("150"))
            .await
            .assert_session_has("status", "The bottle is saved.");
    }
    send(&app, &person, ("PUT", &path), "/shelf", form("160"))
        .await
        .assert_invalid(&["form"]);
    assert_eq!(saved(&bottle).await?.as_deref(), Some("150.00"));
    Ok(())
}

#[laravel::test]
async fn story_7_13_own_value_stays_when_a_bottle_moves(app: Application) -> laravel::Result<()> {
    let (person, _, bottle) = one_bottle().await?;
    save(&app, &person, &bottle, "150").await?;
    bottles::open(&person, bottle.id, date(2026, 3, 7)).await?;
    assert_eq!(saved(&bottle).await?.as_deref(), Some("150.00"));
    bottles::finish(&person, bottle.id, BottleStatus::Open, date(2026, 3, 8)).await?;
    assert_eq!(saved(&bottle).await?.as_deref(), Some("150.00"));
    bottles::undo(&person, bottle.id, BottleStatus::Finished).await?;
    assert_eq!(saved(&bottle).await?.as_deref(), Some("150.00"));
    Ok(())
}

#[laravel::test]
async fn sec_7_13_nobody_reads_or_sets_someone_elses_own_value(app: Application) -> laravel::Result<()> {
    let (person, _, bottle) = one_bottle().await?;
    save(&app, &person, &bottle, "150").await?;
    let (stranger, admin) = (User::factory().create().await?, common::admin().await?);
    for other in [&stranger, &admin] {
        app.get(format!("/bottles/{}/edit", bottle.id))
            .acting_as(other)
            .await
            .assert_not_found();
        save(&app, other, &bottle, "1").await?.assert_not_found();
    }
    assert_eq!(saved(&bottle).await?.as_deref(), Some("150.00"));
    Ok(())
}

/// Only the bottle's own page takes one, so the other forms can't slip it in.
#[laravel::test]
async fn sec_7_13_other_forms_ignore_own_and_store_prices(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let form = json!({ "state": "owned", "price": "50", "own_value": "150", "store_price": "70" });
    let path = format!("/catalog/{}/shelf", product.id);
    send(&app, &person, ("POST", &path), "/shelf", form).await;
    let added = person.bottles().get().await?;
    assert_eq!(added.len(), 1);
    assert_eq!(added[0].own_value, None);

    suggest(&app, &person, json!({ "name": "Tin Weathervane", "store_price": "70" })).await;
    let suggested = Product::first_where(Product::name.eq("Tin Weathervane")).await?;
    assert_eq!(suggested.map(|product| product.store_price), Some(None));
    Ok(())
}

#[laravel::test]
async fn story_7_13_own_value_is_in_the_export(app: Application) -> laravel::Result<()> {
    let (person, product, bottle) = one_bottle().await?;
    common::add_bottles(&person, &product, &NewBottles::default()).await?;
    save(&app, &person, &bottle, "150.5").await?;
    let mut product = product;
    update!(product {
        store_price: "7654.32".parse::<Decimal>()?
    })
    .await?;

    let json = app.get("/profile/export/bourbon.json").acting_as(&person).await.text();
    let export: Value = serde_json::from_str(&json)?;
    let bottles = &export["bourbons"][0]["bottles"];
    assert_eq!(
        [&bottles[0]["own_value"], &bottles[1]["own_value"]],
        [&json!(150.5), &Value::Null]
    );

    let csv = app.get("/profile/export/bottles.csv").acting_as(&person).await.text();
    let rows: Vec<_> = csv.lines().collect();
    assert!(rows[0].ends_with(",Stopper letter,Your own value"), "{csv}");
    assert!(rows[1].ends_with(",150.5") && rows[2].ends_with(','), "{csv}");
    Ok(())
}

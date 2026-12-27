mod common;

use app::models::{Product, Release, ShelfState, Tasting, User};
use app::stash::tastings::{self, Rating};
use app::stash::{NewBottles, shelf};
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::civil::{Date, date};
use serde_json::{Value, json};

use common::{add_bottles, send_rating, shelf_state, shown_tastings, submit};

async fn person_and_bourbon() -> laravel::Result<(User, Product)> {
    let person = User::factory().create().await?;
    let product = Product::factory().approved().create().await?;
    Ok((person, product))
}

async fn tasted(person: &User, product: &Product, on: Date, stars: &str) -> laravel::Result<Tasting> {
    let stars: laravel::numeric::Decimal = stars.parse()?;
    let tasting = create!(Tasting::factory() { user: person, product: product, tasted_on: on, stars: stars }).await?;
    shelf::settle(person, product.id).await?;
    Ok(tasting)
}

fn ids(shown: &Value) -> Vec<Value> {
    let items = shown["items"].as_array().cloned().unwrap_or_default();
    items.iter().map(|item| item["id"].clone()).collect()
}

fn path(tasting: &Tasting) -> String {
    format!("/tastings/{}", tasting.id)
}

/// The version the bourbon's page shows for a tasting.
fn version(shown: &Value, tasting: &Tasting) -> Value {
    let items = shown["items"].as_array().cloned().unwrap_or_default();
    let item = items.iter().find(|item| item["id"] == json!(tasting.id));
    item.map_or(Value::Null, |item| item["version"].clone())
}

#[laravel::test]
async fn story_3_3_latest_on_shelf_average_on_page(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let other = Product::factory().approved().create().await?;
    let unrated = Product::factory().approved().create().await?;
    let newest = tasted(&person, &product, date(2026, 5, 2), "4").await?;
    let same_day = tasted(&person, &product, date(2026, 5, 2), "2.5").await?;
    let oldest = tasted(&person, &product, date(2025, 1, 1), "5").await?;
    tasted(&person, &other, date(2026, 1, 1), "1").await?;
    let friend = User::factory().create().await?;
    tasted(&friend, &product, date(2026, 6, 1), "0.5").await?;

    let shown = shown_tastings(&app, &person, &product).await;
    // By date, then the one added last. (4 + 2.5 + 5) / 3 = 3.83
    assert_eq!(ids(&shown), [json!(same_day.id), json!(newest.id), json!(oldest.id)]);
    assert_eq!((&shown["latest"], &shown["average"]), (&json!("2.5"), &json!("3.8")));
    assert_eq!((&shown["total"], &shown["newest_id"]), (&json!(3), &json!(oldest.id)));

    let ratings = tastings::ratings(&person, &[product.id, other.id, unrated.id]).await?;
    assert_eq!(ratings.len(), 2);
    let expected = Rating {
        product_id: product.id,
        latest: "2.5".parse()?,
        average: "3.8".parse()?,
        tastings: 3,
    };
    assert_eq!(ratings.get(&product.id), Some(&expected));
    assert!(tastings::ratings(&person, &[]).await?.is_empty());

    let results = app.get("/catalog").acting_as(&person).await;
    let mine = json!({ product.id.to_string(): "2.5", other.id.to_string(): "1" });
    results.assert_inertia().equals("my_ratings", mine);

    shelf::mark_tasted(&person, unrated.id, None).await?;
    let stash = app.get("/shelf?tab=tasted").acting_as(&person).await;
    stash.assert_inertia().satisfies("bourbons.data", |rows: Vec<Value>| {
        let shown: Vec<_> = rows.iter().map(|row| (&row["id"], &row["my_rating"])).collect();
        shown
            == [
                (&json!(unrated.id), &Value::Null),
                (&json!(other.id), &json!("1")),
                (&json!(product.id), &json!("2.5")),
            ]
    });
    Ok(())
}

#[laravel::test]
async fn story_3_3_no_tastings_yet(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let shown = shown_tastings(&app, &person, &product).await;
    assert_eq!((&shown["latest"], &shown["average"]), (&Value::Null, &Value::Null));
    assert_eq!(
        (&shown["total"], &shown["items"], &shown["last_page"]),
        (&json!(0), &json!([]), &json!(1))
    );
    Ok(())
}

#[laravel::test]
async fn story_3_3_a_long_history_comes_in_pages(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let mut tasting = tasted(&person, &product, date(2026, 1, 1), "4").await?;
    let first = tasting.id;
    for day in 2..=11 {
        tasting = tasted(&person, &product, date(2026, 1, day), "4").await?;
    }

    let shown = shown_tastings(&app, &person, &product).await;
    assert_eq!((ids(&shown).len(), &shown["last_page"]), (10, &json!(2)));
    assert_eq!(ids(&shown)[0], json!(tasting.id));

    // Page 9 is gone, so it's the last one there is.
    for page in ["2", "9"] {
        app.get(format!("/catalog/{}?tastings={page}", product.id))
            .acting_as(&person)
            .await
            .assert_inertia()
            .equals("tastings.page", 2)
            .equals("tastings.total", 11)
            .equals("tastings.items.0.id", first);
    }
    Ok(())
}

#[laravel::test]
async fn story_3_4_everything_on_a_tasting_can_be_changed(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let release = create!(Release::factory() { product: &product }).await?;
    let tasting = tasted(&person, &product, date(2026, 1, 1), "4").await?;
    let shown = shown_tastings(&app, &person, &product).await;
    let tag = shown["flavor_tags"][4].clone();

    app.get(format!("{}/edit", path(&tasting)))
        .acting_as(&person)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Tastings/Edit")
        .equals("tasting.id", tasting.id)
        .equals("product.releases.0.id", release.id);

    let form = json!({
        "shown_version": version(&shown, &tasting),
        "stars": "2",
        "tasted_on": "2026-02-02",
        "release_id": release.id,
        "nose": "Apples",
        "palate": "Honey",
        "finish": "Long",
        "flavor_tags": [tag["id"]],
    });
    send_rating(&app, &person, "PUT", &path(&tasting), form)
        .await
        .assert_redirect_to(format!("/catalog/{}", product.id))
        .assert_session_has("status", "Tasting saved.");

    let after = shown_tastings(&app, &person, &product).await;
    let saved = &after["items"][0];
    assert_eq!(
        (&saved["stars"], &saved["tasted_on"]),
        (&json!("2"), &json!("2026-02-02"))
    );
    assert_eq!(
        (&saved["nose"], &saved["palate"], &saved["finish"]),
        (&json!("Apples"), &json!("Honey"), &json!("Long"))
    );
    assert_eq!(
        (&saved["release"]["id"], &saved["flavor_tags"]),
        (&json!(release.id), &json!([tag]))
    );
    assert_ne!(saved["version"], version(&shown, &tasting));
    assert_eq!((&after["latest"], &after["total"]), (&json!("2"), &json!(1)));
    Ok(())
}

#[laravel::test]
async fn story_3_4_the_same_rules_hold_when_changing(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let elsewhere = Release::factory().create().await?;
    let tasting = tasted(&person, &product, date(2026, 1, 1), "4").await?;
    let shown = shown_tastings(&app, &person, &product).await;

    for (field, wrong) in [
        ("stars", json!("0")),
        ("tasted_on", json!("2999-01-01")),
        ("release_id", json!(elsewhere.id)),
        ("flavor_tags", json!([0])),
    ] {
        let form = json!({ "shown_version": version(&shown, &tasting), field: wrong });
        send_rating(&app, &person, "PUT", &path(&tasting), form)
            .await
            .assert_invalid(&[field]);
    }
    assert_eq!(shown_tastings(&app, &person, &product).await, shown);
    Ok(())
}

#[laravel::test]
async fn story_3_4_an_old_page_changes_nothing(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let tasting = tasted(&person, &product, date(2026, 1, 1), "4").await?;
    let shown = shown_tastings(&app, &person, &product).await;
    let old = version(&shown, &tasting);
    let tag = &shown["flavor_tags"][0]["id"];

    // Only a flavor is new, and that counts as a change too. The second time is a double tap.
    for _ in 0..2 {
        let form = json!({ "shown_version": old, "flavor_tags": [tag] });
        send_rating(&app, &person, "PUT", &path(&tasting), form)
            .await
            .assert_session_has("status", "Tasting saved.");
    }
    let newer = shown_tastings(&app, &person, &product).await;
    assert_ne!(version(&newer, &tasting), old);

    for wrong in [old.clone(), Value::Null] {
        let form = json!({ "shown_version": wrong, "stars": "1" });
        send_rating(&app, &person, "PUT", &path(&tasting), form)
            .await
            .assert_invalid(&["form"]);
        submit(
            &app,
            &person,
            "DELETE",
            &path(&tasting),
            &json!({ "shown_version": wrong }),
        )
        .await
        .assert_session_has(
            "status",
            "This tasting changed after you opened the page, so it wasn't removed. This is how it looks now.",
        );
    }
    assert_eq!(shown_tastings(&app, &person, &product).await, newer);
    Ok(())
}

#[laravel::test]
async fn story_3_4_removing_updates_rating_and_average(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let older = tasted(&person, &product, date(2026, 1, 1), "5").await?;
    let latest = tasted(&person, &product, date(2026, 2, 1), "2").await?;
    let shown = shown_tastings(&app, &person, &product).await;
    assert_eq!((&shown["latest"], &shown["average"]), (&json!("2"), &json!("3.5")));

    submit(
        &app,
        &person,
        "DELETE",
        &path(&latest),
        &json!({ "shown_version": version(&shown, &latest) }),
    )
    .await
    .assert_session_has("status", "Tasting removed.");

    let left = shown_tastings(&app, &person, &product).await;
    assert_eq!(ids(&left), [json!(older.id)]);
    assert_eq!(
        (&left["latest"], &left["average"], &left["total"]),
        (&json!("5"), &json!("5"), &json!(1))
    );
    assert_eq!(shelf_state(&person, &product).await?, Some(ShelfState::Tasted));
    Ok(())
}

/// What the state becomes when nothing is left at all is story 2.8.
#[laravel::test]
async fn story_3_4_removing_keeps_owned_and_wishlist(app: Application) -> laravel::Result<()> {
    let (person, owned) = person_and_bourbon().await?;
    let wanted = Product::factory().approved().create().await?;
    add_bottles(&person, &owned, &NewBottles::default()).await?;
    shelf::put_on_wishlist(&person, wanted.id, None).await?;

    for (product, state) in [(&owned, ShelfState::Owned), (&wanted, ShelfState::Wishlist)] {
        let tasting = tasted(&person, product, date(2026, 1, 1), "4").await?;
        let shown = shown_tastings(&app, &person, product).await;
        submit(
            &app,
            &person,
            "DELETE",
            &path(&tasting),
            &json!({ "shown_version": version(&shown, &tasting) }),
        )
        .await;
        assert_eq!(shown_tastings(&app, &person, product).await["total"], 0);
        assert_eq!(shelf_state(&person, product).await?, Some(state));
    }
    Ok(())
}

#[laravel::test]
async fn story_3_4_other_user_404(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let someone = User::factory().create().await?;
    let tasting = tasted(&person, &product, date(2026, 1, 1), "4").await?;
    let shown = shown_tastings(&app, &person, &product).await;
    let right = json!({ "shown_version": version(&shown, &tasting) });

    app.get(format!("{}/edit", path(&tasting)))
        .acting_as(&someone)
        .await
        .assert_not_found();
    send_rating(&app, &someone, "PUT", &path(&tasting), right.clone())
        .await
        .assert_not_found();
    submit(&app, &someone, "DELETE", &path(&tasting), &right)
        .await
        .assert_not_found();

    assert_eq!(shown_tastings(&app, &person, &product).await, shown);
    assert_eq!(shown_tastings(&app, &someone, &product).await["total"], 0);
    Ok(())
}

#[laravel::test]
async fn sec_tastings_need_a_login(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let tasting = tasted(&person, &product, date(2026, 1, 1), "4").await?;

    app.get(format!("{}/edit", path(&tasting)))
        .await
        .assert_redirect_to("/login");
    app.put(path(&tasting))
        .form([("stars", "1")])
        .await
        .assert_redirect_to("/login");
    app.delete(path(&tasting)).await.assert_redirect_to("/login");
    assert_eq!(person.tastings().count().await?, 1);
    Ok(())
}

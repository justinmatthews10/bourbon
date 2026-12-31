//! The stats page as a whole. What each part of it says is in `analytics_<part>.rs`.

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use app::models::{BottleStatus, Product, User};
use laravel::db;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use serde_json::{Value, json};

use common::analytics::{bought, fixture_person, from, own, rated, shown};
use common::bourbon;

const PARTS: [&str; 12] = [
    "summary",
    "at_store_prices",
    "buy_again",
    "not_tried",
    "distilleries",
    "styles",
    "best_styles",
    "rarities",
    "price_and_rating",
    "flavors",
    "proof",
    "whiskeys",
];

async fn everything(app: &Application, person: &User) -> Vec<Value> {
    let mut parts = Vec::new();
    for part in PARTS {
        parts.push(shown(app, person, part).await);
    }
    parts
}

#[laravel::test]
async fn sec_7_a_guest_goes_to_the_login_page(app: Application) -> laravel::Result<()> {
    app.get("/analytics").await.assert_redirect_to("/login");
    Ok(())
}

#[laravel::test]
async fn story_7_a_new_person_sees_that_nothing_is_there_yet(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    app.get("/analytics")
        .acting_as(&person)
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_inertia()
        .component("Analytics/Index")
        .equals("summary", Value::Null)
        .equals(
            "at_store_prices",
            json!({ "total": null, "not_counted": 0, "own_values": 0, "oldest_price_on": null }),
        )
        .equals("buy_again", json!({ "whiskeys": [], "total": 0 }))
        .equals("not_tried", json!({ "whiskeys": [], "total": 0, "on_shelf": 0 }))
        .equals("distilleries", json!({ "chart": null }))
        .equals("best_styles", json!({ "chart": null, "not_counted": 0 }))
        .equals("rarities", json!({ "chart": null, "not_counted": 0 }))
        .equals("whiskeys", json!({}))
        .equals("price_and_rating", json!({ "chart": null, "not_counted": 0 }))
        .equals("flavors", json!({ "chart": null, "loved": 0, "tagged": 0 }))
        .equals("proof", json!({ "chart": null }))
        .equals("styles", json!({ "chart": null, "counted": 0, "not_counted": 0 }));
    Ok(())
}

#[laravel::test]
async fn sec_7_nobody_sees_the_stats_of_someone_else(app: Application) -> laravel::Result<()> {
    let nobody = User::factory().create().await?;
    let nothing = everything(&app, &nobody).await;
    let other = fixture_person(&app).await?;
    assert_eq!(everything(&app, &nobody).await, nothing);

    let id = other.id;
    for address in [
        format!("/analytics?user={id}"),
        format!("/analytics?user_id={id}"),
        format!("/analytics?id={id}"),
    ] {
        app.get(address)
            .acting_as(&nobody)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("summary", &nothing[0]);
    }
    app.get(format!("/analytics/{id}"))
        .acting_as(&nobody)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn story_7_a_big_shelf_takes_no_more_queries(app: Application) -> laravel::Result<()> {
    let person = fixture_person(&app).await?;
    own(&person, &bourbon("Zinc Heron").await?, 1).await?;
    let queries = Arc::new(AtomicUsize::new(0));
    let counter = queries.clone();
    db::listen(move |_| {
        counter.fetch_add(1, Ordering::Relaxed);
    });

    let mut counts = Vec::new();
    for more in [0, 40] {
        for number in 0..more {
            let product = bourbon(&format!("Zinc Heron {number}")).await?;
            bought(&person, &product, Some("45.50"), Some(date(2026, 3, 7))).await?;
            rated(&person, &product, "4.5", date(2026, 3, 8)).await?;
            own(&person, &from(&format!("Mill {number}")).await?, 1).await?;
        }
        queries.store(0, Ordering::Relaxed);
        app.get("/analytics").acting_as(&person).await.assert_ok();
        counts.push(queries.load(Ordering::Relaxed));
    }
    assert!(counts[0] > 0);
    assert_eq!(counts[0], counts[1]);
    Ok(())
}

/// Every chart's expected numbers count on this shelf being exactly what the file says.
#[laravel::test]
async fn story_7_the_fixture_shelf_is_the_one_in_the_file(app: Application) -> laravel::Result<()> {
    let person = fixture_person(&app).await?;
    let bottles = person.bottles().get().await?;
    let with = |status| bottles.iter().filter(|bottle| bottle.status == status).count();
    let counts = [BottleStatus::Sealed, BottleStatus::Open, BottleStatus::Finished].map(with);
    assert_eq!(counts, [5, 5, 7]);
    assert_eq!(bottles.iter().filter(|bottle| bottle.price.is_none()).count(), 4);
    assert_eq!(bottles.iter().filter(|bottle| bottle.release_id.is_some()).count(), 1);
    let first_finished = bottles.iter().filter_map(|bottle| bottle.finished_on).min();
    assert_eq!(first_finished, Some(date(2025, 5, 1)));
    assert_eq!(person.tastings().count().await?, 11);
    assert_eq!(Product::query().count().await?, 9);
    let tags = db::table("tasting_flavor_tags").count().await?;
    assert_eq!(tags, 19);
    Ok(())
}

//! Story 2.12: finished bottles have their own tab, and only their owner sees it.

mod common;

use app::models::BottleStatus::{Finished, Sealed};
use app::models::ShelfState::{Tasted, Wishlist};
use app::models::{Product, ShelfSort, Tasting, User};
use app::stash::{bottles, shelf};
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::civil::{Date, date};
use serde_json::{Value, json};

use common::{add_one, bourbon, put_on_shelf, send, shelf_state, shown_names};

const DAY: Date = date(2026, 4, 5);

async fn finished_on(person: &User, product: &Product, day: Date) -> laravel::Result<()> {
    let bottle = add_one(person, product).await?;
    bottles::finish(person, bottle.id, Sealed, day).await?;
    Ok(())
}

/// By name: one that's only finished, one that's also sealed, one that's also wanted, one only tasted, one only owned.
async fn collector() -> laravel::Result<(User, [Product; 5])> {
    let person = create!(User::factory() { shelf_sort: ShelfSort::Name }).await?;
    let [gone, half, wanted, poured, full] = [
        bourbon("Amber Gone").await?,
        bourbon("Birch Half").await?,
        bourbon("Cedar Wanted").await?,
        bourbon("Dune Poured").await?,
        bourbon("Elm Full").await?,
    ];
    finished_on(&person, &gone, DAY).await?;
    finished_on(&person, &half, DAY).await?;
    add_one(&person, &half).await?;
    finished_on(&person, &wanted, DAY).await?;
    shelf::put_on_wishlist(&person, wanted.id, Some(Tasted)).await?;
    put_on_shelf(&person, &poured, Some(Tasted)).await?;
    add_one(&person, &full).await?;
    Ok((person, [gone, half, wanted, poured, full]))
}

async fn props(app: &Application, person: &User, path: &str) -> Value {
    let mut props = json!({});
    let page = app.get(path).acting_as(person).await.assert_ok().assert_inertia();
    for name in ["tab", "totals", "bourbons"] {
        page.satisfies(name, |shown: Value| {
            props[name] = shown;
            true
        });
    }
    props
}

#[laravel::test]
async fn story_2_12_finished_has_its_own_tab(app: Application) -> laravel::Result<()> {
    let (person, _) = collector().await?;
    for (asked, expected) in [
        ("", &["Birch Half", "Elm Full"][..]),
        ("?tab=finished", &["Amber Gone", "Birch Half", "Cedar Wanted"]),
        ("?tab=tasted", &["Dune Poured"]),
        ("?tab=wishlist", &["Cedar Wanted"]),
        // It combines with the filters.
        ("?tab=finished&status=sealed", &["Birch Half"]),
        // While searching, the tabs are a filter.
        ("?q=birch&state=finished", &["Birch Half"]),
        ("?q=amber&state=tasted", &[]),
        ("?q=amber", &["Amber Gone"]),
    ] {
        assert_eq!(
            shown_names(&app, &person, &format!("/shelf{asked}")).await,
            expected,
            "{asked}"
        );
    }
    let shown = props(&app, &person, "/shelf?tab=finished").await;
    assert_eq!(shown["tab"], "finished");
    assert_eq!(
        shown["totals"],
        json!({ "owned": 2, "finished": 3, "tasted": 1, "wishlist": 1 })
    );
    let row = &shown["bourbons"]["data"][1];
    assert_eq!(
        [
            &row["state"],
            &row["sealed"],
            &row["finished"],
            &row["last_finished_on"]
        ],
        [&json!("owned"), &json!(1), &json!(1), &json!("2026-04-05")]
    );
    Ok(())
}

#[laravel::test]
async fn story_2_12_the_last_one_finished_comes_first(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    for (name, days) in [
        ("Amber", &[2][..]),
        ("Birch", &[9, 1]),
        ("Cedar", &[5]),
        // The same day goes by name.
        ("Alder", &[5]),
    ] {
        let product = bourbon(name).await?;
        for day in days {
            finished_on(&person, &product, date(2026, 4, *day)).await?;
        }
    }
    // Someone else's day doesn't move it.
    let amber = Product::first_where(Product::name.eq("Amber")).await?.expect("Amber");
    finished_on(&User::factory().create().await?, &amber, date(2026, 4, 20)).await?;

    let path = "/shelf?tab=finished";
    assert_eq!(
        shown_names(&app, &person, path).await,
        ["Birch", "Alder", "Cedar", "Amber"]
    );
    let shown = props(&app, &person, path).await;
    assert_eq!(shown["bourbons"]["data"][0]["last_finished_on"], "2026-04-09");
    Ok(())
}

#[laravel::test]
async fn story_2_12_undo_and_removing_take_it_out_again(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let product = bourbon("Zinc Heron").await?;
    let bottle = add_one(&person, &product).await?;
    let listed = async || shown_names(&app, &person, "/shelf?tab=finished").await.len();

    bottles::finish(&person, bottle.id, Sealed, DAY).await?;
    assert_eq!(listed().await, 1);
    bottles::undo(&person, bottle.id, Finished).await?;
    assert_eq!(listed().await, 0);

    // With a finished bottle left, the messages name the tab it's under.
    let second = add_one(&person, &product).await?;
    bottles::finish(&person, bottle.id, Sealed, DAY).await?;
    let path = format!("/bottles/{}", second.id);
    let version = json!({ "shown_version": serde_json::to_value(second.updated_at)? });
    send(&app, &person, ("DELETE", &path), "/shelf", version)
        .await
        .assert_session_has("status", "The bottle is removed. Zinc Heron is under Finished.");
    shelf::put_on_wishlist(&person, product.id, Some(Tasted)).await?;
    let path = format!("/catalog/{}/shelf", product.id);
    send(
        &app,
        &person,
        ("DELETE", &path),
        "/shelf",
        json!({ "shown": "wishlist" }),
    )
    .await
    .assert_session_has("status", "Zinc Heron is off your wishlist, and under Finished now.");
    shelf::put_on_wishlist(&person, product.id, Some(Tasted)).await?;
    let tasted = json!({ "state": "tasted", "shown": "wishlist" });
    send(&app, &person, ("POST", &path), "/shelf", tasted)
        .await
        .assert_session_has(
            "status",
            "Zinc Heron is under Finished, because you finished a bottle of it.",
        );
    assert_eq!(shelf_state(&person, &product).await?, Some(Tasted));
    assert_eq!(listed().await, 1);
    Ok(())
}

#[laravel::test]
async fn story_2_12_nobody_elses_bottles_count(app: Application) -> laravel::Result<()> {
    let (_, [gone, ..]) = collector().await?;
    let other = User::factory().create().await?;
    put_on_shelf(&other, &gone, Some(Wishlist)).await?;
    create!(Tasting::factory() { user: &other, product: &gone }).await?;

    let shown = props(&app, &other, "/shelf?tab=finished").await;
    assert_eq!(shown["bourbons"]["total"], 0);
    assert_eq!(
        shown["totals"],
        json!({ "owned": 0, "finished": 0, "tasted": 0, "wishlist": 1 })
    );
    Ok(())
}

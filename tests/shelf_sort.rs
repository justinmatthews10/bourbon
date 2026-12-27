//! Story 1.3: the order of my shelf.

mod common;

use app::models::Availability::{Allocated, Discontinued, Everyday, Limited, Wide};
use app::models::ShelfState::{Tasted, Wishlist};
use app::models::{BottleStatus, Product, ProductStatus, ShelfSort, Tasting, User};
use app::stash::{NewBottles, bottles, shelf};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use laravel::time::civil::date;
use serde_json::json;

use common::{add_bottles, add_one, bourbon, person_and_bourbon, put_on_shelf, send, shown_names, suggested_by};

/// Chooses an order the way the page does. Returns the person as the next page finds them.
async fn sort(app: &Application, person: &User, sort: &str) -> laravel::Result<User> {
    send(app, person, ("PUT", "/shelf/sort"), "/shelf", json!({ "sort": sort }))
        .await
        .assert_redirect_to("/shelf");
    User::find_or_fail(person.id).await
}

async fn sorted(app: &Application, person: &User, by: &str) -> laravel::Result<Vec<String>> {
    let person = sort(app, person, by).await?;
    Ok(shown_names(app, &person, "/shelf").await)
}

async fn rated(person: &User, product: &Product, day: i8, stars: &str) -> laravel::Result<()> {
    let stars: laravel::numeric::Decimal = stars.parse()?;
    create!(Tasting::factory() { user: person, product: product, tasted_on: date(2026, 3, day), stars: stars }).await?;
    Ok(())
}

#[laravel::test]
async fn story_1_3_sort_applies_to_grid_and_list(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    for (name, proof, availability) in [
        ("Cedar", "90", Limited),
        ("amber", "120.5", Everyday),
        ("Dune", "90", Discontinued),
        ("Birch", "100", Allocated),
        ("Elm", "99.9", Wide),
    ] {
        let proof: laravel::numeric::Decimal = proof.parse()?;
        let product =
            create!(Product::factory().approved() { name: name, proof: proof, availability: availability }).await?;
        add_one(&person, &product).await?;
    }
    // A suggestion that waits for review has no rarity yet.
    let waiting = create!(Product::factory() { name: "Aspen", status: ProductStatus::Draft }).await?;
    suggested_by(&person, &waiting).await?;
    add_one(&person, &waiting).await?;

    let by_name = ["amber", "Aspen", "Birch", "Cedar", "Dune", "Elm"];
    assert_eq!(sorted(&app, &person, "name").await?, by_name);
    // The names decide between equal proofs.
    let by_proof = ["amber", "Birch", "Elm", "Aspen", "Cedar", "Dune"];
    assert_eq!(sorted(&app, &person, "proof").await?, by_proof);
    let by_rarity = ["Dune", "Birch", "Cedar", "Elm", "amber", "Aspen"];
    assert_eq!(sorted(&app, &person, "rarity").await?, by_rarity);
    // Both views show this same page. It says which order it's in.
    app.get("/shelf")
        .acting_as(&sort(&app, &person, "rarity").await?)
        .await
        .assert_inertia()
        .equals("sort", "rarity");
    Ok(())
}

#[laravel::test]
async fn story_1_3_unrated_go_last(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    for (name, ratings) in [
        ("Amber", &[][..]),
        ("Birch", &[(1, "5"), (2, "2")]),
        ("Cedar", &[]),
        ("Dune", &[(1, "0.5"), (2, "4")]),
        ("Elm", &[(1, "4")]),
    ] {
        let product = bourbon(name).await?;
        add_one(&person, &product).await?;
        for (day, stars) in ratings {
            rated(&person, &product, *day, stars).await?;
        }
    }
    // By the latest rating.
    let rating = ["Dune", "Elm", "Birch", "Amber", "Cedar"];
    assert_eq!(sorted(&app, &person, "my_rating").await?, rating);
    Ok(())
}

#[laravel::test]
async fn story_1_3_recently_added_goes_by_when_it_was_added(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let person = User::factory().create().await?;
    let bought_last_week = NewBottles {
        purchase_date: Some(date(2026, 3, 8)),
        ..NewBottles::default()
    };
    let amber = bourbon("Amber").await?;
    let first = add_one(&person, &amber).await?;
    app.travel(1.minutes());
    // Two at the same moment go by name.
    for name in ["Cedar", "Birch"] {
        add_bottles(&person, &bourbon(name).await?, &bought_last_week).await?;
    }
    assert_eq!(shown_names(&app, &person, "/shelf").await, ["Birch", "Cedar", "Amber"]);

    // On the shelf before, and the new bottle has no purchase date.
    app.travel(1.minutes());
    let second = add_one(&person, &amber).await?;
    let newest_first = ["Amber", "Birch", "Cedar"];
    assert_eq!(
        shown_names(&app, &person, "/shelf").await,
        newest_first,
        "without choosing"
    );
    assert_eq!(sorted(&app, &person, "recently_added").await?, newest_first);

    app.travel(1.minutes());
    add_one(&person, &bourbon("Dune").await?).await?;
    let newest_first = ["Dune", "Amber", "Birch", "Cedar"];
    assert_eq!(shown_names(&app, &person, "/shelf").await, newest_first);

    // Opening, finishing and rating add nothing.
    app.travel(1.minutes());
    bottles::open(&person, first.id, date(2026, 4, 1)).await?;
    bottles::finish(&person, second.id, BottleStatus::Sealed, date(2026, 4, 1)).await?;
    rated(&person, &amber, 1, "4").await?;
    assert_eq!(shown_names(&app, &person, "/shelf").await, newest_first);
    Ok(())
}

#[laravel::test]
async fn story_1_3_moving_to_tasted_is_not_adding(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let person = User::factory().create().await?;
    let amber = bourbon("Amber").await?;
    put_on_shelf(&person, &amber, Some(Wishlist)).await?;
    app.travel(1.minutes());
    put_on_shelf(&person, &bourbon("Birch").await?, Some(Tasted)).await?;
    app.travel(1.minutes());
    shelf::mark_tasted(&person, amber.id, Some(Wishlist)).await?;
    assert_eq!(
        shown_names(&app, &person, "/shelf?tab=tasted").await,
        ["Birch", "Amber"]
    );
    Ok(())
}

#[laravel::test]
async fn story_1_3_open_first_then_sealed(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    for (name, opened) in [("Amber", 0), ("Birch", 1), ("Cedar", 0), ("Dune", 2)] {
        let two = NewBottles {
            count: 2,
            ..NewBottles::default()
        };
        let added = add_bottles(&person, &bourbon(name).await?, &two).await?;
        for bottle in added.iter().take(opened) {
            bottles::open(&person, bottle.id, date(2026, 4, 1)).await?;
        }
    }
    assert_eq!(
        sorted(&app, &person, "open_first").await?,
        ["Birch", "Dune", "Amber", "Cedar"]
    );
    Ok(())
}

#[laravel::test]
async fn story_1_3_combines_with_filters_and_tabs(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    for (name, proof, state) in [
        ("Amber", 90, Tasted),
        ("Birch", 110, Tasted),
        ("Cedar", 100, Wishlist),
        ("Dune", 105, Tasted),
    ] {
        let product = create!(Product::factory().approved() {
            name: name, proof: laravel::numeric::Decimal::from(proof)
        })
        .await?;
        put_on_shelf(&person, &product, Some(state)).await?;
        if name != "Birch" {
            rated(&person, &product, 1, "4").await?;
            shelf::settle(&person, product.id).await?;
        }
    }
    let person = sort(&app, &person, "proof").await?;
    let found = shown_names(&app, &person, "/shelf?tab=tasted").await;
    assert_eq!(found, ["Birch", "Dune", "Amber"]);
    let found = shown_names(&app, &person, "/shelf?tab=tasted&rating=4").await;
    assert_eq!(found, ["Dune", "Amber"]);
    assert_eq!(shown_names(&app, &person, "/shelf?tab=wishlist").await, ["Cedar"]);
    Ok(())
}

#[laravel::test]
async fn story_1_3_choice_remembered(app: Application) -> laravel::Result<()> {
    let (person, _) = person_and_bourbon().await?;
    let friend = User::factory().create().await?;
    assert_eq!(person.shelf_sort, ShelfSort::RecentlyAdded);

    // It goes back to the first page of what was on screen.
    let path = "/shelf/sort?tab=tasted&style=wheated&distillery=Tin+Shed+%26+Sons&page=3";
    send(&app, &person, ("PUT", path), "/shelf", json!({ "sort": "proof" }))
        .await
        .assert_redirect_to("/shelf?tab=tasted&style=wheated&distillery=Tin+Shed+%26+Sons");
    let saved = User::find_or_fail(person.id).await?;
    assert_eq!(saved.shelf_sort, ShelfSort::Proof);
    assert_eq!(
        User::find_or_fail(friend.id).await?.shelf_sort,
        ShelfSort::RecentlyAdded
    );
    app.get("/shelf")
        .acting_as(&saved)
        .await
        .assert_inertia()
        .equals("sort", "proof");

    for nonsense in [json!({ "sort": "price" }), json!({ "sort": "" }), json!({})] {
        send(&app, &person, ("PUT", "/shelf/sort"), "/shelf", nonsense)
            .await
            .assert_invalid(&["sort"]);
    }
    assert_eq!(User::find_or_fail(person.id).await?.shelf_sort, ShelfSort::Proof);
    Ok(())
}

#[laravel::test]
async fn story_1_3_search_keeps_relevance_order(app: Application) -> laravel::Result<()> {
    let mut person = User::factory().create().await?;
    for (name, proof) in [("Amber Heron", 130), ("Heron Tall", 120), ("Heron", 80)] {
        let product = create!(Product::factory().approved() {
            name: name, proof: laravel::numeric::Decimal::from(proof)
        })
        .await?;
        add_one(&person, &product).await?;
    }
    for chosen in [ShelfSort::Proof, ShelfSort::Name, ShelfSort::RecentlyAdded] {
        update!(person { shelf_sort: chosen }).await?;
        let found = shown_names(&app, &person, "/shelf?q=heron").await;
        assert_eq!(found, ["Heron", "Heron Tall", "Amber Heron"], "{chosen:?}");
    }
    Ok(())
}

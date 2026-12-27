//! Story 1.3: the order of my shelf.

mod common;

use app::models::Availability::{Allocated, Discontinued, Everyday, Limited, Wide};
use app::models::ShelfState::{Tasted, Wishlist};
use app::models::{Product, ProductStatus, ShelfSort, Tasting, User};
use app::stash::{NewBottles, bottles, shelf};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::testing::prelude::*;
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
async fn story_1_3_unrated_and_undated_go_last(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let bought = |day| NewBottles {
        purchase_date: day,
        ..NewBottles::default()
    };
    for (name, days, ratings) in [
        ("Amber", &[None][..], &[][..]),
        ("Birch", &[Some(1), Some(8)], &[(1, "5"), (2, "2")]),
        ("Cedar", &[Some(5), None], &[]),
        ("Dune", &[None], &[(1, "0.5"), (2, "4")]),
        ("Elm", &[Some(8)], &[(1, "4")]),
    ] {
        let product = bourbon(name).await?;
        for day in days {
            add_bottles(&person, &product, &bought(day.map(|day| date(2026, 3, day)))).await?;
        }
        for (day, stars) in ratings {
            rated(&person, &product, *day, stars).await?;
        }
    }
    // By the newest purchase date.
    let recent = ["Birch", "Elm", "Cedar", "Amber", "Dune"];
    assert_eq!(shown_names(&app, &person, "/shelf").await, recent, "without choosing");
    assert_eq!(sorted(&app, &person, "recently_added").await?, recent);
    // By the latest rating.
    let rating = ["Dune", "Elm", "Birch", "Amber", "Cedar"];
    assert_eq!(sorted(&app, &person, "my_rating").await?, rating);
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

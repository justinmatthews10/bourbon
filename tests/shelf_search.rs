//! Story 1.1: finding something on my own shelf, whatever tab is open.

mod common;

use app::models::ShelfState::{Tasted, Wishlist};
use app::models::{BottleStatus, Product, ProductAlias, Tasting, User};
use app::stash::{NewBottles, bottles};
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use serde_json::json;

use common::{add_bottles, add_one, bourbon, put_on_shelf, shown_names};

#[laravel::test]
async fn story_1_1_shows_state_rating_bottle_counts(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let owned = bourbon("Zinc Heron").await?;
    let tasted = bourbon("Zinc Lark").await?;
    let wanted = bourbon("Zinc Wren").await?;
    let three = NewBottles {
        count: 3,
        ..NewBottles::default()
    };
    let first = add_bottles(&person, &owned, &three).await?.remove(0);
    bottles::open(&person, first.id, date(2026, 4, 5)).await?;
    for (day, stars) in [(9, "4.5"), (2, "2")] {
        let stars: laravel::numeric::Decimal = stars.parse()?;
        create!(Tasting::factory() { user: &person, product: &owned, tasted_on: date(2026, 3, day), stars: stars })
            .await?;
    }
    put_on_shelf(&person, &tasted, Some(Tasted)).await?;
    put_on_shelf(&person, &wanted, Some(Wishlist)).await?;

    // The same from any tab.
    for tab in ["owned", "tasted", "wishlist"] {
        app.get(format!("/shelf?tab={tab}&q=zin"))
            .acting_as(&person)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("q", "zin")
            .equals("tab", tab)
            .equals("bourbons.total", 3)
            .equals("bourbons.data.0.name", "Zinc Heron")
            .equals("bourbons.data.0.state", "owned")
            .equals("bourbons.data.0.my_rating", "4.5")
            .equals("bourbons.data.0.sealed", 2)
            .equals("bourbons.data.0.open", 1)
            .equals("bourbons.data.1.state", "tasted")
            .equals("bourbons.data.1.my_rating", json!(null))
            .equals("bourbons.data.2.state", "wishlist");
    }
    Ok(())
}

#[laravel::test]
async fn story_1_1_finds_by_name_brand_distillery_and_other_names(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let product = create!(Product::factory().approved() {
        name: "Rung No. 7", brand: "Crooked Ladder", distillery_name: "Made-Up Hollow"
    })
    .await?;
    create!(ProductAlias::factory() { product: &product, name: "Old Splinter" }).await?;
    add_one(&person, &product).await?;
    add_one(&person, &bourbon("Zinc Heron").await?).await?;

    for typed in ["rung", "crook", "hollow", "splint", "ladder%20made-up", "RUNG"] {
        let found = shown_names(&app, &person, &format!("/shelf?q={typed}")).await;
        assert_eq!(found, ["Rung No. 7"], "{typed}");
    }
    // Only punctuation is no search, so the tab shows.
    assert_eq!(shown_names(&app, &person, "/shelf?q=%25%00").await.len(), 2);
    Ok(())
}

#[laravel::test]
async fn story_1_1_exact_and_starts_with_come_first(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    for name in ["Heron Tall", "Heron", "Amber Heron"] {
        add_one(&person, &bourbon(name).await?).await?;
    }
    let found = shown_names(&app, &person, "/shelf?q=heron").await;
    assert_eq!(found, ["Heron", "Heron Tall", "Amber Heron"]);
    Ok(())
}

#[laravel::test]
async fn story_1_2_killed_matches_finished(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let gone = bourbon("Zinc Heron").await?;
    let bottle = add_one(&person, &gone).await?;
    bottles::finish(&person, bottle.id, BottleStatus::Sealed, date(2026, 4, 5)).await?;
    add_one(&person, &bourbon("Tin Lark").await?).await?;
    put_on_shelf(&person, &bourbon("Port Finished").await?, Some(Tasted)).await?;

    for typed in ["killed", "KILLED", "%20killed%20"] {
        let found = shown_names(&app, &person, &format!("/shelf?q={typed}")).await;
        assert_eq!(found, ["Zinc Heron"], "{typed}");
    }
    // A name with the word in it still counts.
    let found = shown_names(&app, &person, "/shelf?q=finished").await;
    assert_eq!(found, ["Port Finished", "Zinc Heron"]);
    // With another word it's an ordinary search.
    assert!(shown_names(&app, &person, "/shelf?q=killed%20zinc").await.is_empty());
    assert!(shown_names(&app, &person, "/shelf?q=kille").await.is_empty());
    Ok(())
}

#[laravel::test]
async fn sec_search_covers_only_my_own_shelf(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let friend = User::factory().create().await?;
    let theirs = bourbon("Zinc Heron").await?;
    let bottle = add_one(&friend, &theirs).await?;
    bottles::finish(&friend, bottle.id, BottleStatus::Sealed, date(2026, 4, 5)).await?;
    put_on_shelf(&person, &bourbon("Zinc Lark").await?, Some(Wishlist)).await?;

    assert_eq!(shown_names(&app, &person, "/shelf?q=zinc").await, ["Zinc Lark"]);
    assert!(shown_names(&app, &person, "/shelf?q=killed").await.is_empty());

    // On both shelves, each sees only their own bottles.
    put_on_shelf(&person, &theirs, Some(Wishlist)).await?;
    app.get("/shelf?q=heron")
        .acting_as(&person)
        .await
        .assert_inertia()
        .equals("bourbons.data.0.state", "wishlist")
        .equals("bourbons.data.0.finished", 0);
    Ok(())
}

//! Story 1.2: narrowing my shelf down.

mod common;

use app::models::BottleStatus::{Finished, Open, Sealed};
use app::models::ShelfState::{Owned, Tasted, Wishlist};
use app::models::Style::{BottledInBond, StraightBourbon, Wheated};
use app::models::{BottleStatus, Product, ShelfSort, Style, Tasting, User};
use app::stash::bottles;
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use serde_json::{Value, json};

use common::{add_one, bourbon, put_on_shelf, shown_names};

async fn styled(name: &str, styles: &[Style], distillery: &str) -> laravel::Result<Product> {
    create!(Product::factory().approved() {
        name: name, styles: styles.to_vec(), distillery_name: distillery
    })
    .await
}

async fn bottle_that_is(person: &User, product: &Product, status: BottleStatus) -> laravel::Result<()> {
    let bottle = add_one(person, product).await?;
    if status != Sealed {
        bottles::open(person, bottle.id, date(2026, 4, 1)).await?;
    }
    if status == Finished {
        bottles::finish(person, bottle.id, Open, date(2026, 4, 5)).await?;
    }
    Ok(())
}

async fn rated(person: &User, product: &Product, day: i8, stars: &str) -> laravel::Result<()> {
    let stars: laravel::numeric::Decimal = stars.parse()?;
    let tasted_on = date(2026, 3, day);
    create!(Tasting::factory() { user: person, product: product, tasted_on: tasted_on, stars: stars }).await?;
    Ok(())
}

/// Someone with four bourbons they own, one they tasted and one they want, sorted by name.
async fn collector() -> laravel::Result<User> {
    let person = create!(User::factory() { shelf_sort: ShelfSort::Name }).await?;
    let soft = styled("Amber Soft", &[StraightBourbon, Wheated], "Made-Up Hollow").await?;
    bottle_that_is(&person, &soft, Open).await?;
    bottle_that_is(&person, &soft, Sealed).await?;
    rated(&person, &soft, 1, "2").await?;
    rated(&person, &soft, 2, "4").await?;

    let loud = styled("Birch Loud", &[StraightBourbon], "Made-Up Hollow").await?;
    bottle_that_is(&person, &loud, Open).await?;
    bottle_that_is(&person, &loud, Finished).await?;
    rated(&person, &loud, 1, "4.5").await?;

    let plain = styled("Cedar Plain", &[Wheated], "Tin Shed & Sons").await?;
    bottle_that_is(&person, &plain, Sealed).await?;
    rated(&person, &plain, 1, "3.5").await?;

    let new = styled("Dune New", &[Wheated], "Tin Shed & Sons").await?;
    bottle_that_is(&person, &new, Sealed).await?;

    let gone = styled("Elm Gone", &[Wheated], "Made-Up Hollow").await?;
    bottle_that_is(&person, &gone, Finished).await?;
    rated(&person, &gone, 1, "5").await?;
    let wanted = styled("Fern Wanted", &[BottledInBond], "Far Mill").await?;
    put_on_shelf(&person, &wanted, Some(Wishlist)).await?;
    Ok(person)
}

#[laravel::test]
async fn story_1_2_filters_combine(app: Application) -> laravel::Result<()> {
    let person = collector().await?;
    for (filters, expected) in [
        ("", &["Amber Soft", "Birch Loud", "Cedar Plain", "Dune New"][..]),
        ("style=wheated", &["Amber Soft", "Cedar Plain", "Dune New"]),
        // The latest rating counts, not the best or the average.
        ("rating=4", &["Amber Soft", "Birch Loud"]),
        ("rating=3", &["Amber Soft", "Birch Loud", "Cedar Plain"]),
        ("rating=5", &[]),
        ("rating=none", &["Dune New"]),
        ("style=wheated&rating=4", &["Amber Soft"]),
        ("status=open", &["Amber Soft", "Birch Loud"]),
        // Any of its bottles is enough.
        ("status=sealed", &["Amber Soft", "Cedar Plain", "Dune New"]),
        ("status=finished", &["Birch Loud"]),
        ("distillery=Tin+Shed+%26+Sons", &["Cedar Plain", "Dune New"]),
        (
            "distillery=Made-Up+Hollow&status=open&style=straight_bourbon&rating=4",
            &["Amber Soft", "Birch Loud"],
        ),
        ("distillery=Tin+Shed+%26+Sons&status=open", &[]),
        ("tab=finished&style=wheated&rating=5&status=finished", &["Elm Gone"]),
        ("tab=wishlist&style=wheated", &[]),
        ("tab=wishlist&style=bottled_in_bond&rating=none", &["Fern Wanted"]),
    ] {
        let found = shown_names(&app, &person, &format!("/shelf?{filters}")).await;
        assert_eq!(found, expected, "{filters}");
    }
    Ok(())
}

#[laravel::test]
async fn story_1_2_filters_combine_with_a_search(app: Application) -> laravel::Result<()> {
    let person = collector().await?;
    for (filters, expected) in [
        ("q=hollow", &["Amber Soft", "Birch Loud", "Elm Gone"][..]),
        ("q=hollow&state=finished", &["Birch Loud", "Elm Gone"]),
        ("q=hollow&state=tasted", &[]),
        ("q=hollow&state=owned&style=wheated", &["Amber Soft"]),
        ("q=hollow&rating=5", &["Elm Gone"]),
        ("q=killed&state=owned", &["Birch Loud"]),
        // The open tab doesn't narrow a search down.
        ("tab=wishlist&q=hollow&status=open", &["Amber Soft", "Birch Loud"]),
        // Without a search, the tab is the state.
        ("state=tasted", &["Amber Soft", "Birch Loud", "Cedar Plain", "Dune New"]),
    ] {
        let found = shown_names(&app, &person, &format!("/shelf?{filters}")).await;
        assert_eq!(found, expected, "{filters}");
    }
    Ok(())
}

#[laravel::test]
async fn story_1_2_says_what_is_filtered_and_leaves_out_nonsense(app: Application) -> laravel::Result<()> {
    let person = collector().await?;
    let nothing = json!({ "state": null, "status": null, "style": null, "distillery": null, "rating": null });
    for (address, expected) in [
        ("/shelf?status=&style=&distillery=&rating=", nothing.clone()),
        (
            "/shelf?status=lost&style=rye&distillery=%00+&rating=6&state=mine",
            nothing.clone(),
        ),
        ("/shelf?state=tasted", nothing),
        (
            "/shelf?q=a&state=owned&status=open&style=wheated&distillery=%00Made-Up+Hollow&rating=4",
            json!({
                "state": "owned", "status": "open", "style": "wheated", "distillery": "Made-Up Hollow", "rating": "4",
            }),
        ),
    ] {
        app.get(address)
            .acting_as(&person)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("filters", expected);
    }
    Ok(())
}

#[laravel::test]
async fn story_1_2_only_offers_what_is_on_the_shelf(app: Application) -> laravel::Result<()> {
    let person = collector().await?;
    let choices = async |person: &User| {
        let mut choices = Value::Null;
        app.get("/shelf")
            .acting_as(person)
            .await
            .assert_ok()
            .assert_inertia()
            .satisfies("choices", |shown: Value| {
                choices = shown;
                true
            });
        choices
    };
    assert_eq!(
        choices(&person).await,
        json!({
            "statuses": ["finished", "open", "sealed"],
            "styles": ["bottled_in_bond", "straight_bourbon", "wheated"],
            "distilleries": ["Far Mill", "Made-Up Hollow", "Tin Shed & Sons"],
            "best_rating": "5",
            "unrated": true,
        })
    );

    // Someone with an empty shelf sees nothing of anyone else's.
    let friend = User::factory().create().await?;
    let nothing = json!({ "statuses": [], "styles": [], "distilleries": [], "best_rating": null, "unrated": false });
    assert_eq!(choices(&friend).await, nothing);

    // Nor does someone who has one of the same bourbons.
    let shared = bourbon("Shared").await?;
    bottle_that_is(&person, &shared, Finished).await?;
    rated(&person, &shared, 1, "4").await?;
    put_on_shelf(&friend, &shared, Some(Wishlist)).await?;
    let found = choices(&friend).await;
    assert_eq!(
        (&found["statuses"], &found["best_rating"], &found["unrated"]),
        (&json!([]), &json!(null), &json!(true))
    );
    Ok(())
}

#[laravel::test]
async fn sec_filters_go_by_my_own_bottles_and_ratings(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let friend = User::factory().create().await?;
    let shared = bourbon("Shared").await?;
    for (someone, state) in [(&person, Owned), (&friend, Tasted)] {
        put_on_shelf(someone, &shared, Some(state)).await?;
    }
    bottle_that_is(&friend, &shared, Finished).await?;
    rated(&friend, &shared, 1, "5").await?;

    for filters in ["status=finished", "rating=1", "q=shared&state=tasted"] {
        assert!(
            shown_names(&app, &person, &format!("/shelf?{filters}"))
                .await
                .is_empty(),
            "{filters}"
        );
    }
    assert_eq!(shown_names(&app, &person, "/shelf?rating=none").await, ["Shared"]);
    Ok(())
}

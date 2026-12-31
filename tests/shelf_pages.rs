mod common;

use app::models::ShelfState::{Owned, Tasted, Wishlist};
use app::models::{Bottle, BottleStatus, Product, ProductStatus, Release, Tasting, User};
use app::stash::{NewBottles, bottles, shelf};
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use serde_json::{Value, json};

use common::{ADDED, add_bottles, person_and_bourbon, send, shelf_state, suggested_by};

async fn add(app: &Application, person: &User, product: &Product, form: Value) -> TestResponse {
    let path = format!("/catalog/{}/shelf", product.id);
    send(app, person, ("POST", &path), &format!("{path}/create"), form).await
}

#[laravel::test]
async fn story_2_1_add_as_owned_tasted_or_wishlist(app: Application) -> laravel::Result<()> {
    for (state, expected, key, message) in [
        ("owned", Owned, ADDED, "Added Zinc Heron to your stash."),
        ("tasted", Tasted, "status", "Zinc Heron is marked as tasted."),
        ("wishlist", Wishlist, "status", "Zinc Heron is on your wishlist."),
    ] {
        let (person, product) = person_and_bourbon().await?;
        // What the page sends with nothing else filled in.
        let form = json!({ "state": state, "shown": "", "shown_newest": "0" });
        add(&app, &person, &product, form)
            .await
            .assert_redirect_to(format!("/catalog/{}", product.id))
            .assert_session_has(key, message);

        assert_eq!(shelf_state(&person, &product).await?, Some(expected));
        let bottles = person.bottles().get().await?;
        assert_eq!(bottles.len(), usize::from(expected == Owned));
        for bottle in bottles {
            assert_eq!((bottle.status, bottle.size_ml), (BottleStatus::Sealed, 750));
        }
    }
    Ok(())
}

#[laravel::test]
async fn story_2_1_a_choice_is_needed(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    for state in ["", "borrowed"] {
        add(&app, &person, &product, json!({ "state": state }))
            .await
            .assert_invalid_messages(&[("state", "Choose Owned, Tasted or Wishlist.")]);
    }
    assert_eq!(shelf_state(&person, &product).await?, None);
    Ok(())
}

#[laravel::test]
async fn story_2_1_the_form_sent_twice_adds_once_and_says_so(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let form = json!({ "state": "owned", "shown": "", "shown_newest": "0", "count": "2" });

    add(&app, &person, &product, form.clone())
        .await
        .assert_session_has(ADDED, "Added 2 bottles of Zinc Heron to your stash.");
    add(&app, &person, &product, form).await.assert_session_has(
        "status",
        "Nothing was added this time. Either the form was sent twice, or your bottles changed after you opened it. \
         This is how it is now.",
    );
    assert_eq!(person.bottles().count().await?, 2);
    Ok(())
}

#[laravel::test]
async fn story_2_2_add_without_release(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let release = create!(Release::factory() { product: &product, label: "Batch 7" }).await?;
    let elsewhere = Release::factory().create().await?;
    app.get(format!("/catalog/{}/shelf/create?state=owned", product.id))
        .acting_as(&person)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Shelf/Add")
        .equals("start", "owned")
        .equals("shown", Value::Null)
        .equals("shown_newest", 0)
        .equals("releases.0.label", "Batch 7");

    add(&app, &person, &product, json!({ "state": "owned", "release_id": "" })).await;
    add(
        &app,
        &person,
        &product,
        json!({ "state": "owned", "release_id": release.id.to_string() }),
    )
    .await;
    add(
        &app,
        &person,
        &product,
        json!({ "state": "owned", "release_id": elsewhere.id.to_string() }),
    )
    .await
    .assert_invalid_messages(&[("release_id", "Choose a release from the list, or none.")]);

    let releases = person.bottles().order_by(Bottle::id).pluck(Bottle::release_id).await?;
    assert_eq!(releases, [None, Some(release.id)]);
    Ok(())
}

#[laravel::test]
async fn story_2_3_how_many_creates_n_sealed(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let form = json!({
        "state": "owned", "shown": "", "shown_newest": "0", "count": "3", "price": "54.99", "store": "Corner Shop",
        "purchase_date": "2026-03-07", "size_ml": "1750",
    });
    let mut wrong = form.clone();
    (wrong["count"], wrong["price"], wrong["purchase_date"]) = (json!("25"), json!("lots"), json!("soon"));
    add(&app, &person, &product, wrong).await.assert_invalid_messages(&[
        ("count", "Enter a whole number from 1 to 24."),
        ("price", "Enter an amount from 0 to 999,999.99, like 45.50."),
        ("purchase_date", "Enter a date, or leave it empty."),
    ]);
    let mut empty = form.clone();
    empty["count"] = json!("");
    add(&app, &person, &product, empty)
        .await
        .assert_invalid_messages(&[("count", "Enter a whole number from 1 to 24.")]);

    add(&app, &person, &product, form)
        .await
        .assert_session_has(ADDED, "Added 3 bottles of Zinc Heron to your stash.");

    let bottles = person.bottles().get().await?;
    assert_eq!(bottles.len(), 3);
    for bottle in bottles {
        assert_eq!((bottle.status, bottle.size_ml), (BottleStatus::Sealed, 1750));
        assert_eq!(
            (bottle.price, bottle.store.as_deref()),
            (Some("54.99".parse()?), Some("Corner Shop"))
        );
        assert_eq!(bottle.purchase_date, Some(date(2026, 3, 7)));
    }
    Ok(())
}

#[laravel::test]
async fn story_2_3_a_price_can_have_a_dollar_sign_and_commas(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let price = |price: &str| json!({ "state": "owned", "price": price });
    for (typed, saved) in [
        ("$45", "45"),
        (" $ 45.50 ", "45.50"),
        ("1,200", "1200"),
        ("$1,200.5", "1200.5"),
        ("999,999.99", "999999.99"),
        ("0", "0"),
    ] {
        add(&app, &person, &product, price(typed)).await.assert_valid(&[]);
        let newest = person.bottles().order_by(Bottle::id.desc()).first_or_fail().await?;
        assert_eq!(newest.price, Some(saved.parse()?), "{typed}");
    }

    let count = person.bottles().count().await?;
    // The first two could mean 45.50 or 4,550, so nobody guesses.
    for typed in [
        "45,50",
        "12,34.5",
        "1,2000",
        "$",
        "45$",
        "$$45",
        "1,000,000",
        "45.505",
        "-1",
        ",",
    ] {
        add(&app, &person, &product, price(typed))
            .await
            .assert_invalid_messages(&[("price", "Enter an amount from 0 to 999,999.99, like 45.50.")]);
    }
    assert_eq!(person.bottles().count().await?, count);
    Ok(())
}

#[laravel::test]
async fn story_2_4_keeps_ratings(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    create!(Tasting::factory() { user: &person, product: &product }).await?;
    shelf::settle(&person, product.id).await?;

    add(
        &app,
        &person,
        &product,
        json!({ "state": "wishlist", "shown": "tasted" }),
    )
    .await;
    assert_eq!(shelf_state(&person, &product).await?, Some(Wishlist));
    add(
        &app,
        &person,
        &product,
        json!({ "state": "owned", "shown": "wishlist", "shown_newest": "0" }),
    )
    .await
    .assert_session_has(ADDED, "Found it. Zinc Heron moved to your stash.");

    assert_eq!(shelf_state(&person, &product).await?, Some(Owned));
    assert_eq!(person.tastings().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn story_2_4_a_choice_that_cannot_be_made_says_so(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    add(
        &app,
        &person,
        &product,
        json!({ "state": "wishlist", "shown": "tasted" }),
    )
    .await
    .assert_session_has(
        "status",
        "Your stash changed after you opened that page, so nothing was changed. This is how it is now.",
    );
    add_bottles(&person, &product, &NewBottles::default()).await?;
    add(&app, &person, &product, json!({ "state": "tasted", "shown": "owned" }))
        .await
        .assert_session_has(
            "status",
            "You have a sealed or open bottle of Zinc Heron, so it stays Owned. Nothing was changed.",
        );
    Ok(())
}

#[laravel::test]
async fn story_2_5_the_sender_can_add_a_suggestion_at_once(app: Application) -> laravel::Result<()> {
    let sender = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    for status in [ProductStatus::Draft, ProductStatus::Rejected] {
        let product = create!(Product::factory() { status: status }).await?;
        suggested_by(&sender, &product).await?;
        let create = format!("/catalog/{}/shelf/create", product.id);

        app.get(&create).acting_as(&stranger).await.assert_not_found();
        add(&app, &stranger, &product, json!({ "state": "" }))
            .await
            .assert_not_found();
        app.get(&create).acting_as(&sender).await.assert_ok();
        add(&app, &sender, &product, json!({ "state": "owned" })).await;
        assert_eq!(shelf_state(&sender, &product).await?, Some(Owned));
    }
    app.get("/shelf")
        .acting_as(&sender)
        .await
        .assert_inertia()
        .has_count("bourbons.data", 2);
    Ok(())
}

#[laravel::test]
async fn story_2_7_the_stash_counts_bottles_and_picks_the_oldest(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let bought = |day| NewBottles {
        purchase_date: day,
        ..NewBottles::default()
    };
    let undated = add_bottles(&person, &product, &bought(None)).await?.remove(0);
    let late = add_bottles(&person, &product, &bought(Some(date(2026, 3, 9))))
        .await?
        .remove(0);
    let early = add_bottles(&person, &product, &bought(Some(date(2026, 3, 1))))
        .await?
        .remove(0);
    let line = async |sealed: u64, open: u64, to_open: Option<u64>, to_finish: Option<u64>| {
        app.get("/shelf")
            .acting_as(&person)
            .await
            .assert_ok()
            .assert_inertia()
            .component("Shelf/Index")
            .equals("tab", "owned")
            .equals("bourbons.data.0.id", product.id)
            .equals("bourbons.data.0.sealed", sealed)
            .equals("bourbons.data.0.open", open)
            .equals("bourbons.data.0.next_to_open", to_open)
            .equals("bourbons.data.0.next_to_finish", to_finish);
    };
    line(3, 0, Some(early.id), None).await;

    bottles::open(&person, early.id, date(2026, 4, 5)).await?;
    line(2, 1, Some(late.id), Some(early.id)).await;
    bottles::open(&person, late.id, date(2026, 4, 1)).await?;
    line(1, 2, Some(undated.id), Some(late.id)).await;
    Ok(())
}

#[laravel::test]
async fn story_2_1_each_tab_of_the_stash_lists_its_own(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let friend = User::factory().create().await?;
    for name in ["Older", "Newer"] {
        let product = create!(Product::factory().approved() { name: name }).await?;
        shelf::put_on_wishlist(&person, product.id, None).await?;
        shelf::mark_tasted(&friend, product.id, None).await?;
    }

    app.get("/shelf?tab=wishlist")
        .acting_as(&person)
        .await
        .assert_inertia()
        .equals(
            "totals",
            json!({ "owned": 0, "finished": 0, "tasted": 0, "wishlist": 2 }),
        )
        .has_count("bourbons.data", 2)
        .equals("bourbons.data.0.name", "Newer")
        .equals("bourbons.data.1.name", "Older");
    // An unknown tab is the first one.
    for path in ["/shelf", "/shelf?tab=tasted", "/shelf?tab=nonsense"] {
        app.get(path)
            .acting_as(&person)
            .await
            .assert_ok()
            .assert_inertia()
            .has_count("bourbons.data", 0);
    }
    Ok(())
}

/// Finishing the only bourbon on the last page empties that page. The message about it must still arrive.
#[laravel::test]
async fn story_2_1_a_page_past_the_end_shows_the_last_one(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    for _ in 0..41 {
        let product = Product::factory().approved().create().await?;
        shelf::mark_tasted(&person, product.id, None).await?;
    }
    for (path, page, rows) in [
        ("/shelf?tab=tasted", 1, 40),
        ("/shelf?tab=tasted&page=2", 2, 1),
        ("/shelf?tab=tasted&page=3", 2, 1),
    ] {
        app.get(path)
            .acting_as(&person)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("bourbons.current_page", page)
            .equals("bourbons.last_page", 2)
            .has_count("bourbons.data", rows);
    }
    Ok(())
}

#[laravel::test]
async fn story_2_1_search_results_say_what_is_on_my_shelf(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let other = create!(Product::factory().approved() { name: "Zinc Lark" }).await?;
    add_bottles(
        &person,
        &product,
        &NewBottles {
            count: 2,
            ..NewBottles::default()
        },
    )
    .await?;
    add_bottles(&User::factory().create().await?, &other, &NewBottles::default()).await?;

    app.get("/catalog?q=zinc")
        .acting_as(&person)
        .await
        .assert_inertia()
        .has_count("products.data", 2)
        .has_count("mine", 1)
        .equals(&format!("mine.{}.state", product.id), "owned")
        .equals(&format!("mine.{}.sealed", product.id), 2);
    Ok(())
}

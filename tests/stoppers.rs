//! The letters on Blanton's stoppers: choosing them, the set they make, and who sees it.

mod common;

use app::models::{Bottle, BottleStatus, Product, ProductStatus, StopperLetter, User};
use app::stash::{NewBottles, bottles, shelf, stoppers};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use serde_json::{Value, json};

use common::friends::{befriend, share};
use common::{ADDED, add_bottles, admin, assert_refused, bourbon, remove, send, submit, version};

const ONLY_BLANTONS: &str = "Only a Blanton's stopper has a letter.";
const ONE_BY_ONE: &str = "Each bottle has its own letter. Add them one by one after you save.";

async fn blantons(name: &str) -> laravel::Result<Product> {
    create!(Product::factory().approved() { name: name, brand: "Blanton's" }).await
}

fn with(letter: StopperLetter) -> NewBottles {
    NewBottles {
        stopper_letter: Some(letter),
        ..NewBottles::default()
    }
}

async fn add(person: &User, product: &Product, letter: StopperLetter) -> laravel::Result<Bottle> {
    Ok(add_bottles(person, product, &with(letter)).await?.remove(0))
}

/// What a page says about the set.
async fn shown(app: &Application, viewer: &User, page: &str) -> Value {
    let mut set = Value::Null;
    app.get(page)
        .acting_as(viewer)
        .await
        .assert_ok()
        .assert_inertia()
        .satisfies("stoppers", |stoppers: Value| {
            set = stoppers;
            true
        });
    set
}

fn letters(set: &Value) -> Vec<&str> {
    let stoppers = set.as_array().into_iter().flatten();
    let mut letters: Vec<_> = stoppers.filter_map(|stopper| stopper["letter"].as_str()).collect();
    letters.sort_unstable();
    letters
}

#[laravel::test]
async fn story_2_9_every_blantons_fills_one_set(app: Application) -> laravel::Result<()> {
    use StopperLetter::{B, N, SecondN};
    let person = User::factory().create().await?;
    let (original, gold) = (blantons("Blanton's Original").await?, blantons("Blanton's Gold").await?);
    add(&person, &original, N).await?;
    let open = add(&person, &gold, N).await?;
    bottles::open(&person, open.id, date(2026, 4, 1)).await?;
    add(&person, &gold, SecondN).await?;
    add(&person, &original, B).await?;
    add_bottles(&person, &original, &NewBottles::default()).await?;
    add(&User::factory().create().await?, &original, StopperLetter::S).await?;

    let set = shown(&app, &person, "/shelf").await;
    assert_eq!(letters(&set), ["B", "N", "N:"]);
    let first_n = set
        .as_array()
        .into_iter()
        .flatten()
        .find(|stopper| stopper["letter"] == "N");
    assert_eq!(
        first_n,
        Some(&json!({ "letter": "N", "whiskey": "Blanton's Gold", "status": "open", "spares": 1 }))
    );
    Ok(())
}

#[laravel::test]
async fn story_2_9_only_with_a_blantons_on_the_page(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let (blantons, other) = (blantons("Blanton's Original").await?, bourbon("Zinc Heron").await?);
    add_bottles(&person, &other, &NewBottles::default()).await?;
    assert_eq!(shown(&app, &person, "/shelf").await, Value::Null);

    shelf::put_on_wishlist(&person, blantons.id, None).await?;
    assert_eq!(shown(&app, &person, "/shelf?q=blanton").await, json!([]));
    app.get("/shelf?tab=wishlist")
        .acting_as(&person)
        .await
        .assert_inertia()
        .equals("bourbons.data.0.has_stopper_letter", true);
    app.get("/shelf")
        .acting_as(&person)
        .await
        .assert_inertia()
        .equals("bourbons.data.0.has_stopper_letter", false);
    Ok(())
}

#[laravel::test]
async fn story_2_9_finishing_keeps_a_letter_and_removing_takes_it(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let product = blantons("Blanton's Original").await?;
    let bottle = add(&person, &product, StopperLetter::T).await?;
    bottles::finish(&person, bottle.id, BottleStatus::Sealed, date(2026, 4, 2)).await?;
    assert_eq!(letters(&shown(&app, &person, "/shelf?tab=finished").await), ["T"]);

    remove(&person, &bottle).await?;
    assert!(stoppers::of(&person, None).await?.is_empty());
    Ok(())
}

#[laravel::test]
async fn story_2_9_the_forms_save_change_and_clear_it(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let product = blantons("Blanton's Original").await?;
    let (page, path) = (
        format!("/catalog/{}/shelf/create", product.id),
        format!("/catalog/{}/shelf", product.id),
    );
    app.get(&page)
        .acting_as(&person)
        .await
        .assert_inertia()
        .equals("stoppers", json!([]));
    send(
        &app,
        &person,
        ("POST", &path),
        &page,
        json!({ "state": "owned", "stopper_letter": "N:" }),
    )
    .await
    .assert_session_has(ADDED, format!("Added {} to your stash.", product.name).as_str());
    let bottle = person.bottles().first_or_fail().await?;
    assert_eq!(bottle.stopper_letter, Some(StopperLetter::SecondN));
    app.get(&page)
        .acting_as(&person)
        .await
        .assert_inertia()
        .equals("stoppers", json!(["N:"]));

    // Its own letter isn't one the person has already.
    let edit = format!("/bottles/{}/edit", bottle.id);
    app.get(&edit)
        .acting_as(&person)
        .await
        .assert_inertia()
        .equals("stoppers", json!([]))
        .equals("bottle.stopper_letter", "N:");
    let bottle_path = format!("/bottles/{}", bottle.id);
    for (typed, saved) in [("S", Some(StopperLetter::S)), ("", None)] {
        let shown = Bottle::find_or_fail(bottle.id).await?.updated_at;
        let form = json!({ "shown_version": shown, "stopper_letter": typed });
        send(&app, &person, ("PUT", &bottle_path), &edit, form)
            .await
            .assert_session_has("status", "The bottle is saved.");
        assert_eq!(Bottle::find_or_fail(bottle.id).await?.stopper_letter, saved);
    }

    send(
        &app,
        &person,
        ("POST", &path),
        &page,
        json!({ "state": "owned", "stopper_letter": "X" }),
    )
    .await
    .assert_invalid_messages(&[("stopper_letter", "Choose a letter, or \"Not sure yet\".")]);
    Ok(())
}

#[laravel::test]
async fn story_2_9_refused_where_there_is_none(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let (blantons, other) = (blantons("Blanton's Original").await?, bourbon("Zinc Heron").await?);
    let refused = bottles::add(&person, other.id, &with(StopperLetter::B)).await;
    assert_refused(refused, "stopper_letter", ONLY_BLANTONS);
    let two = NewBottles {
        count: 2,
        ..with(StopperLetter::B)
    };
    assert_refused(
        bottles::add(&person, blantons.id, &two).await,
        "stopper_letter",
        ONE_BY_ONE,
    );

    let bottle = common::add_one(&person, &other).await?;
    let changes = bottles::Changes {
        details: with(StopperLetter::B),
        own_value: None,
        opened_on: None,
        finished_on: None,
    };
    let refused = bottles::change(&person, bottle.id, Some(bottle.updated_at), &changes).await;
    assert_refused(refused, "stopper_letter", ONLY_BLANTONS);
    app.get(format!("/catalog/{}/shelf/create", other.id))
        .acting_as(&person)
        .await
        .assert_inertia()
        .equals("stoppers", Value::Null);
    Ok(())
}

#[laravel::test]
async fn story_2_9_the_brand_counts_however_its_written(_app: Application) -> laravel::Result<()> {
    for (brand, expected) in [
        ("Blanton's", true),
        ("Blanton’s", true),
        ("BLANTONS", true),
        ("Blanton", false),
        ("Blanton's Bar", false),
    ] {
        let product = create!(Product::factory() { brand: brand }).await?;
        assert_eq!(stoppers::has_letter(&product), expected, "{brand}");
    }
    Ok(())
}

/// More letters than bottles would tell a friend that some are finished.
#[laravel::test]
async fn sec_2_9_friends_see_only_letters_of_bottles_they_see(app: Application) -> laravel::Result<()> {
    use StopperLetter::{A, B, L};
    let (viewer, mut owner) = (User::factory().create().await?, User::factory().create().await?);
    befriend(&viewer, &owner).await?;
    let product = blantons("Blanton's Original").await?;
    add(&owner, &product, B).await?;
    let finished = add(&owner, &product, L).await?;
    bottles::finish(&owner, finished.id, BottleStatus::Sealed, date(2026, 4, 2)).await?;
    let second_b = add(&owner, &product, B).await?;
    bottles::finish(&owner, second_b.id, BottleStatus::Sealed, date(2026, 4, 2)).await?;
    let mut unapproved = blantons("Blanton's Moonquartz").await?;
    add(&owner, &unapproved, A).await?;
    update!(unapproved {
        status: ProductStatus::Draft
    })
    .await?;

    let page = format!("/friends/{}", owner.id);
    let only_b = json!([{ "letter": "B", "whiskey": "Blanton's Original", "status": "sealed", "spares": 0 }]);
    assert_eq!(shown(&app, &viewer, &page).await, only_b);

    // Even a Blanton's on a shared wishlist says nothing about bottles that aren't shared.
    shelf::put_on_wishlist(&owner, blantons("Blanton's Gold").await?.id, None).await?;
    share(&mut owner, (false, true, false)).await?;
    assert_eq!(shown(&app, &viewer, &format!("{page}?tab=wishlist")).await, Value::Null);
    app.get(&page)
        .acting_as(&User::factory().create().await?)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn story_2_9_a_merge_keeps_letters_only_on_a_blantons(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    for (kept, expected) in [
        (blantons("Blanton's Kept").await?, Some(StopperLetter::O)),
        (bourbon("Zinc Heron").await?, None),
    ] {
        let from = blantons("Blanton's Twin").await?;
        let bottle = add(&person, &from, StopperLetter::O).await?;
        let form = json!({ "shown_version": version(&from).await?, "shown_kept_version": version(&kept).await? });
        let path = format!("/admin/catalog/{}/merge/{}", from.id, kept.id);
        submit(&app, &admin().await?, "POST", &path, &form)
            .await
            .assert_redirect_to(format!("/admin/catalog/{}", kept.id));
        let bottle = Bottle::find_or_fail(bottle.id).await?;
        assert_eq!((bottle.product_id, bottle.stopper_letter), (kept.id, expected));
    }
    Ok(())
}

#[laravel::test]
async fn story_2_9_the_export_has_the_letter(_app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    add(&person, &blantons("Blanton's Original").await?, StopperLetter::SecondN).await?;
    let export = serde_json::to_value(app::export::of(&person).await?)?;
    assert_eq!(export["bourbons"][0]["bottles"][0]["stopper_letter"], "N:");
    let csv = app::export::csv::bottles(&app::export::of(&person).await?);
    assert!(
        csv.contains(",Stopper letter,") && csv.trim_end().ends_with(",N:,"),
        "{csv}"
    );
    Ok(())
}

#[laravel::test]
async fn story_2_9_regression_a_corrected_brand_leaves_the_set(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let product = blantons("Corrected Barrel").await?;
    add(&person, &product, StopperLetter::T).await?;

    let form = common::review_form(&product, json!({ "brand": "Zinc Heron" })).await?;
    let path = format!("/admin/catalog/{}", product.id);
    submit(&app, &admin().await?, "PUT", &path, &form)
        .await
        .assert_session_has("status", "Your changes are saved.");
    assert_eq!(stoppers::of(&person, None).await?, []);
    Ok(())
}

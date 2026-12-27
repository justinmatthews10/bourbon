mod common;

use app::models::{FlavorTag, Product, ProductStatus, Release, ShelfState, Tasting, User};
use app::stash::{NewBottles, shelf};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use serde_json::{Value, json};

use common::{add_bottles, send_rating, shelf_state, shown_tastings, suggested_by};

async fn person_and_bourbon() -> laravel::Result<(User, Product)> {
    let person = User::factory().create().await?;
    let product = Product::factory().approved().create().await?;
    Ok((person, product))
}

fn rate_path(product: &Product) -> String {
    format!("/catalog/{}/tastings", product.id)
}

async fn rate(app: &Application, person: &User, product: &Product, changes: Value) -> TestResponse {
    send_rating(app, person, "POST", &rate_path(product), changes).await
}

#[laravel::test]
async fn story_3_1_rating_adds_tasted(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;

    rate(&app, &person, &product, json!({}))
        .await
        .assert_redirect_to(format!("/catalog/{}", product.id))
        .assert_session_has("status", "Rating saved. This bourbon is on your shelf as Tasted now.");

    assert_eq!(shelf_state(&person, &product).await?, Some(ShelfState::Tasted));
    let saved = person.tastings().first_or_fail().await?;
    assert_eq!((saved.stars, saved.tasted_on), ("3.5".parse()?, date(2026, 3, 7)));
    assert_eq!((saved.product_id, saved.release_id), (product.id, None));
    Ok(())
}

#[laravel::test]
async fn story_3_1_rating_keeps_wishlist_and_owned(app: Application) -> laravel::Result<()> {
    let (person, wanted) = person_and_bourbon().await?;
    let owned = Product::factory().approved().create().await?;
    shelf::put_on_wishlist(&person, wanted.id, None).await?;
    add_bottles(&person, &owned, &NewBottles::default()).await?;

    for (product, state) in [(&wanted, ShelfState::Wishlist), (&owned, ShelfState::Owned)] {
        rate(&app, &person, product, json!({}))
            .await
            .assert_session_has("status", "Rating saved.");
        assert_eq!(shelf_state(&person, product).await?, Some(state));
    }
    Ok(())
}

#[laravel::test]
async fn story_3_1_stars_go_from_half_to_five_in_halves(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;

    for wrong in [
        json!("0"),
        json!("5.5"),
        json!("-1"),
        json!("lots"),
        json!(""),
        Value::Null,
    ] {
        let refused = rate(&app, &person, &product, json!({ "stars": wrong })).await;
        refused.assert_invalid_messages(&[("stars", "Choose from half a star to 5 stars.")]);
    }
    rate(&app, &person, &product, json!({ "stars": "3.25" }))
        .await
        .assert_invalid_messages(&[("stars", "Choose whole or half stars.")]);
    assert_eq!(person.tastings().count().await?, 0);
    assert_eq!(shelf_state(&person, &product).await?, None);

    for right in ["0.5", "5"] {
        rate(&app, &person, &product, json!({ "stars": right })).await;
    }
    assert_eq!(person.tastings().count().await?, 2);
    Ok(())
}

#[laravel::test]
async fn story_3_1_the_date_is_needed_and_not_in_the_future(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    // The latest today anywhere on earth, UTC+14.
    let latest = laravel::now().plus(14.hours()).date();
    let future = "That date's in the future. Pick today or earlier.";

    for (wrong, message) in [
        (json!(latest.tomorrow()?), future),
        (json!("0026-03-07"), "Check the year of that date."),
        (json!("soon"), "Enter the date you tasted it."),
        (json!(""), "Enter the date you tasted it."),
    ] {
        rate(&app, &person, &product, json!({ "tasted_on": wrong }))
            .await
            .assert_invalid_messages(&[("tasted_on", message)]);
    }
    assert_eq!(person.tastings().count().await?, 0);

    rate(&app, &person, &product, json!({ "tasted_on": latest })).await;
    assert_eq!(person.tastings().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn story_3_1_a_release_must_be_one_of_the_bourbons_own(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let own = create!(Release::factory() { product: &product }).await?;
    let elsewhere = Release::factory().create().await?;

    rate(&app, &person, &product, json!({ "release_id": elsewhere.id }))
        .await
        .assert_invalid_messages(&[("release_id", "Choose a release from the list, or none.")]);
    assert_eq!(person.tastings().count().await?, 0);

    rate(&app, &person, &product, json!({ "release_id": own.id })).await;
    let shown = shown_tastings(&app, &person, &product).await;
    assert_eq!(
        shown["items"][0]["release"],
        json!({ "id": own.id, "label": own.label })
    );
    Ok(())
}

#[laravel::test]
async fn story_3_1_the_same_form_sent_twice_is_saved_once(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let tag = FlavorTag::query().first_or_fail().await?;
    let form = json!({ "nose": "Warm bread", "flavor_tags": [tag.id], "newest_shown": 0 });

    rate(&app, &person, &product, form.clone()).await;
    rate(&app, &person, &product, form.clone())
        .await
        .assert_session_has("status", "You saved this rating already, so it wasn't added twice.");
    assert_eq!(person.tastings().count().await?, 1);

    // Something else on it makes it another rating, even from the same page.
    for (field, value) in [
        ("stars", json!("4")),
        ("tasted_on", json!("2026-03-08")),
        ("nose", json!("Toast")),
        ("palate", json!("Honey")),
        ("finish", json!("Long")),
        ("flavor_tags", json!([])),
    ] {
        let before = person.tastings().count().await?;
        let mut other = form.clone();
        other[field] = value;
        rate(&app, &person, &product, other).await;
        assert_eq!(person.tastings().count().await?, before + 1, "{field}");
    }

    // The page made after the first one was saved can save an equal one.
    let newest: Option<u64> = person.tastings().max(Tasting::id).await?;
    let mut again = form;
    again["newest_shown"] = json!(newest);
    rate(&app, &person, &product, again).await;
    assert_eq!(person.tastings().count().await?, 8);
    Ok(())
}

#[laravel::test]
async fn story_3_2_stars_only_ok(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;

    let form = json!({ "nose": "", "palate": "  ", "finish": "", "release_id": "" });
    rate(&app, &person, &product, form).await.assert_valid(&[]);

    let shown = shown_tastings(&app, &person, &product).await;
    let saved = &shown["items"][0];
    assert_eq!(saved["stars"], "3.5");
    for empty in ["nose", "palate", "finish", "release"] {
        assert_eq!(saved[empty], Value::Null, "{empty}");
    }
    assert_eq!(saved["flavor_tags"], json!([]));
    Ok(())
}

#[laravel::test]
async fn story_3_2_notes_and_flavors_are_saved(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let tags = FlavorTag::query().order_by(FlavorTag::id).limit(3).get().await?;
    let long = "é".repeat(1000);

    let form = json!({
        "nose": "Warm bread\n\nand apples",
        "palate": long,
        "finish": "Short",
        "flavor_tags": [tags[2].id, tags[0].id, tags[2].id],
    });
    rate(&app, &person, &product, form).await.assert_valid(&[]);

    let shown = shown_tastings(&app, &person, &product).await;
    let saved = &shown["items"][0];
    assert_eq!(saved["nose"], "Warm bread\n\nand apples");
    assert_eq!((&saved["palate"], &saved["finish"]), (&json!(long), &json!("Short")));
    let names: Vec<_> = saved["flavor_tags"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tag| tag["name"].clone())
        .collect();
    assert_eq!(names, [json!(tags[0].name), json!(tags[2].name)]);
    assert_eq!(
        shown["flavor_tags"].as_array().map(Vec::len),
        Some(FlavorTag::query().count().await? as usize)
    );
    Ok(())
}

#[laravel::test]
async fn story_3_2_limits_are_checked(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;

    for field in ["nose", "palate", "finish"] {
        for (wrong, message) in [
            ("x".repeat(1001), "Use 1000 characters or fewer."),
            ("a\0b".to_owned(), "Use only letters, numbers, symbols and line breaks."),
        ] {
            rate(&app, &person, &product, json!({ field: wrong }))
                .await
                .assert_invalid_messages(&[(field, message)]);
        }
    }
    rate(&app, &person, &product, json!({ "flavor_tags": [0] }))
        .await
        .assert_invalid_messages(&[("flavor_tags", "Choose flavors from the list.")]);
    assert_eq!(person.tastings().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn sec_only_bourbons_the_person_can_see_can_be_rated(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let someone = User::factory().create().await?;

    for status in [ProductStatus::Draft, ProductStatus::Rejected] {
        let product = Product::factory().create().status(status).await?;
        suggested_by(&someone, &product).await?;

        rate(&app, &person, &product, json!({})).await.assert_not_found();
        rate(&app, &someone, &product, json!({})).await.assert_valid(&[]);
        assert_eq!(shelf_state(&someone, &product).await?, Some(ShelfState::Tasted));
    }
    send_rating(&app, &person, "POST", "/catalog/0/tastings", json!({}))
        .await
        .assert_not_found();
    assert_eq!(person.tastings().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn sec_rating_needs_a_login(app: Application) -> laravel::Result<()> {
    let product = Product::factory().approved().create().await?;
    app.post(rate_path(&product))
        .form([("stars", "4"), ("tasted_on", "2026-03-07")])
        .await
        .assert_redirect_to("/login");
    assert_eq!(Tasting::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn story_a_1_a_rating_never_lands_on_a_merged_bourbon(app: Application) -> laravel::Result<()> {
    let (person, kept) = person_and_bourbon().await?;
    let mut gone = Product::factory().approved().create().await?;
    update!(gone {
        status: ProductStatus::Merged,
        merged_into: &kept
    })
    .await?;

    rate(&app, &person, &gone, json!({}))
        .await
        .assert_redirect_to(format!("/catalog/{}", kept.id))
        .assert_invalid(&["form"]);
    assert_eq!(person.tastings().count().await?, 0);
    Ok(())
}

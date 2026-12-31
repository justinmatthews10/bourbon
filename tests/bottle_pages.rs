mod common;

use app::models::ShelfState::{Owned, Tasted, Wishlist};
use app::models::{Bottle, BottleStatus, Product, Release, Tasting, User};
use app::stash::{NewBottles, bottles, shelf};
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use serde_json::{Value, json};

use common::{add_bottles, send, shelf_state};

const CHANGED: &str = "That bottle changed after you opened the page, so nothing was changed. This is how it is now.";

/// Someone with one sealed bottle of Zinc Heron, bought on March 7.
async fn one_bottle() -> laravel::Result<(User, Product, Bottle)> {
    let person = User::factory().create().await?;
    let product = create!(Product::factory().approved() { name: "Zinc Heron" }).await?;
    let new = NewBottles {
        purchase_date: Some(date(2026, 3, 7)),
        price: Some("54.99".parse()?),
        ..NewBottles::default()
    };
    let bottle = add_bottles(&person, &product, &new).await?.remove(0);
    Ok((person, product, bottle))
}

async fn set_status(app: &Application, person: &User, bottle: &Bottle, method: &str, form: Value) -> TestResponse {
    let path = format!("/bottles/{}/status", bottle.id);
    send(app, person, (method, &path), "/shelf?tab=owned", form).await
}

async fn status(bottle: &Bottle) -> laravel::Result<BottleStatus> {
    Ok(Bottle::find_or_fail(bottle.id).await?.status)
}

async fn version(bottle: &Bottle) -> laravel::Result<Value> {
    Ok(serde_json::to_value(Bottle::find_or_fail(bottle.id).await?.updated_at)?)
}

#[laravel::test]
async fn story_2_7_open_finish_and_undo_from_a_page(app: Application) -> laravel::Result<()> {
    let (person, product, bottle) = one_bottle().await?;
    add_bottles(&person, &product, &NewBottles::default()).await?;

    let open = json!({ "status": "open", "shown": "sealed", "on": "2026-04-01" });
    // The second time is a double tap.
    for _ in 0..2 {
        set_status(&app, &person, &bottle, "PUT", open.clone())
            .await
            .assert_redirect_to("/shelf?tab=owned")
            .assert_session_has("status", "Zinc Heron opened.");
    }
    let finish = json!({ "status": "finished", "shown": "open", "on": "2026-04-02" });
    set_status(&app, &person, &bottle, "PUT", finish)
        .await
        .assert_session_has("status", "Zinc Heron finished.");
    let now = Bottle::find_or_fail(bottle.id).await?;
    assert_eq!(
        (now.opened_on, now.finished_on),
        (Some(date(2026, 4, 1)), Some(date(2026, 4, 2)))
    );

    set_status(&app, &person, &bottle, "DELETE", json!({ "shown": "finished" }))
        .await
        .assert_redirect_to("/shelf?tab=owned")
        .assert_session_has("status", "Undone. Zinc Heron is open again.");
    set_status(&app, &person, &bottle, "DELETE", json!({ "shown": "open" }))
        .await
        .assert_session_has("status", "Undone. Zinc Heron is sealed again.");
    assert_eq!(status(&bottle).await?, BottleStatus::Sealed);
    Ok(())
}

#[laravel::test]
async fn story_2_7_last_finished_moves_to_tasted(app: Application) -> laravel::Result<()> {
    let (person, product, bottle) = one_bottle().await?;

    let finish = json!({ "status": "finished", "shown": "sealed", "on": "2026-04-02" });
    set_status(&app, &person, &bottle, "PUT", finish)
        .await
        .assert_session_has("status", "Last bottle of Zinc Heron finished. It's under Finished now.");

    assert_eq!(shelf_state(&person, &product).await?, Some(Tasted));
    app.get(format!("/catalog/{}", product.id))
        .acting_as(&person)
        .await
        .assert_inertia()
        .equals("mine.state", "tasted")
        .equals("mine.has_history", true)
        .has_count("mine.bottles", 1)
        .equals("mine.bottles.0.status", "finished")
        .equals("mine.bottles.0.finished_on", "2026-04-02");

    set_status(&app, &person, &bottle, "DELETE", json!({ "shown": "finished" })).await;
    assert_eq!(shelf_state(&person, &product).await?, Some(Owned));
    Ok(())
}

#[laravel::test]
async fn story_2_7_finish_rejects_date_before_open(app: Application) -> laravel::Result<()> {
    let (person, _, bottle) = one_bottle().await?;
    let to_open = |on: &str| json!({ "status": "open", "shown": "sealed", "on": on });
    set_status(&app, &person, &bottle, "PUT", to_open("2026-03-06"))
        .await
        .assert_invalid_messages(&[("opened_on", "The opened date can't be before the purchase date.")]);
    set_status(&app, &person, &bottle, "PUT", to_open("9999-01-01"))
        .await
        .assert_invalid_messages(&[("opened_on", "That date's in the future. Pick today or earlier.")]);
    for no_date in ["", "yesterday"] {
        set_status(&app, &person, &bottle, "PUT", to_open(no_date))
            .await
            .assert_invalid_messages(&[("on", "Enter a date.")]);
    }
    set_status(&app, &person, &bottle, "PUT", to_open("2026-03-20")).await;

    let finish = json!({ "status": "finished", "shown": "open", "on": "2026-03-19" });
    set_status(&app, &person, &bottle, "PUT", finish)
        .await
        .assert_invalid_messages(&[("finished_on", "The finished date can't be before the opened date.")]);
    assert_eq!(status(&bottle).await?, BottleStatus::Open);
    Ok(())
}

#[laravel::test]
async fn story_2_7_a_tap_on_an_old_page_says_nothing_changed(app: Application) -> laravel::Result<()> {
    let (person, _, bottle) = one_bottle().await?;
    bottles::open(&person, bottle.id, date(2026, 4, 1)).await?;

    for form in [
        json!({ "status": "open", "shown": "sealed", "on": "2026-04-05" }),
        json!({ "status": "finished", "shown": "sealed", "on": "2026-04-05" }),
    ] {
        set_status(&app, &person, &bottle, "PUT", form)
            .await
            .assert_session_has("status", CHANGED);
    }
    set_status(&app, &person, &bottle, "DELETE", json!({ "shown": "finished" }))
        .await
        .assert_session_has("status", CHANGED);
    assert_eq!(status(&bottle).await?, BottleStatus::Open);
    // Sealed is what Undo is for.
    set_status(
        &app,
        &person,
        &bottle,
        "PUT",
        json!({ "status": "sealed", "shown": "open", "on": "2026-04-05" }),
    )
    .await
    .assert_invalid(&["status"]);
    Ok(())
}

#[laravel::test]
async fn story_2_7_other_user_404(app: Application) -> laravel::Result<()> {
    let (_, product, bottle) = one_bottle().await?;
    let stranger = User::factory().create().await?;

    let open = json!({ "status": "open", "shown": "sealed", "on": "2026-04-01" });
    set_status(&app, &stranger, &bottle, "PUT", open)
        .await
        .assert_not_found();
    set_status(&app, &stranger, &bottle, "DELETE", json!({ "shown": "sealed" }))
        .await
        .assert_not_found();
    assert_eq!(status(&bottle).await?, BottleStatus::Sealed);
    app.get(format!("/catalog/{}", product.id))
        .acting_as(&stranger)
        .await
        .assert_inertia()
        .equals("mine.state", Value::Null)
        .equals("mine.has_history", false)
        .has_count("mine.bottles", 0);
    Ok(())
}

#[laravel::test]
async fn story_2_8_other_user_404(app: Application) -> laravel::Result<()> {
    let (person, product, bottle) = one_bottle().await?;
    let stranger = User::factory().create().await?;
    let path = format!("/bottles/{}", bottle.id);
    let form = json!({ "shown_version": version(&bottle).await?, "price": "1" });

    let edit = app.get(format!("{path}/edit")).acting_as(&stranger).await;
    edit.assert_not_found();
    for method in ["PUT", "DELETE"] {
        send(&app, &stranger, (method, &path), "/shelf", form.clone())
            .await
            .assert_not_found();
    }
    // An entry has no address of its own: this one can only be about the stranger's.
    let shelf = format!("/catalog/{}/shelf", product.id);
    send(
        &app,
        &stranger,
        ("DELETE", &shelf),
        "/shelf",
        json!({ "shown": "owned" }),
    )
    .await;
    assert_eq!(Bottle::find_or_fail(bottle.id).await?.price, Some("54.99".parse()?));
    assert_eq!(shelf_state(&person, &product).await?, Some(Owned));
    Ok(())
}

#[laravel::test]
async fn story_2_8_change_a_bottle_on_its_page(app: Application) -> laravel::Result<()> {
    let (person, product, bottle) = one_bottle().await?;
    let release = create!(Release::factory() { product: &product, label: "Batch 7" }).await?;
    let path = format!("/bottles/{}", bottle.id);
    let edit = format!("{path}/edit");
    let shown = version(&bottle).await?;
    app.get(&edit)
        .acting_as(&person)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Bottles/Edit")
        .equals("bottle.version", shown.clone())
        .equals("bottle.price", "54.99")
        .equals("bottle.purchase_date", "2026-03-07")
        .equals("releases.0.id", release.id);
    let form = json!({
        "shown_version": shown, "release_id": release.id.to_string(), "price": "", "store": "Corner Shop",
        "purchase_date": "2026-03-09", "size_ml": "1000",
    });

    let mut wrong = form.clone();
    wrong["price"] = json!("-1");
    send(&app, &person, ("PUT", &path), &edit, wrong)
        .await
        .assert_redirect_to(&edit)
        .assert_invalid(&["price"]);
    send(&app, &person, ("PUT", &path), &edit, form.clone())
        .await
        .assert_redirect_to(format!("/catalog/{}", product.id))
        .assert_session_has("status", "The bottle is saved.");

    let now = Bottle::find_or_fail(bottle.id).await?;
    assert_eq!((now.release_id, now.price, now.size_ml), (Some(release.id), None, 1000));
    assert_eq!(
        (now.store.as_deref(), now.purchase_date),
        (Some("Corner Shop"), Some(date(2026, 3, 9)))
    );

    let mut late = form;
    late["store"] = json!("Another Shop");
    late["price"] = json!("$61");
    // An error, not a message on a fresh page: the page then keeps what was typed.
    send(&app, &person, ("PUT", &path), &edit, late.clone())
        .await
        .assert_redirect_to(&edit)
        .assert_invalid_messages(&[(
            "form",
            "This bottle changed after you opened the page, so nothing was saved. What you entered is still here. Save \
             again to replace the newer version.",
        )]);
    late["shown_version"] = version(&bottle).await?;
    send(&app, &person, ("PUT", &path), &edit, late)
        .await
        .assert_session_has("status", "The bottle is saved.");
    assert_eq!(Bottle::find_or_fail(bottle.id).await?.price, Some("61".parse()?));
    Ok(())
}

#[laravel::test]
async fn story_2_8_removing_says_where_the_bourbon_is_now(app: Application) -> laravel::Result<()> {
    for (before, message) in [
        (None, "The bottle is removed, and Zinc Heron is out of your stash."),
        (Some(Wishlist), "The bottle is removed. Zinc Heron is on your wishlist."),
        (Some(Tasted), "The bottle is removed. Zinc Heron is under Tasted."),
        (Some(Owned), "The bottle is removed."),
    ] {
        let person = User::factory().create().await?;
        let product = create!(Product::factory().approved() { name: "Zinc Heron" }).await?;
        match before {
            Some(Wishlist) => drop(shelf::put_on_wishlist(&person, product.id, None).await?),
            Some(Tasted) => drop(shelf::mark_tasted(&person, product.id, None).await?),
            Some(Owned) => drop(add_bottles(&person, &product, &NewBottles::default()).await?),
            None => {}
        }
        let bottle = add_bottles(&person, &product, &NewBottles::default()).await?.remove(0);
        let path = format!("/bottles/{}", bottle.id);
        let edit = format!("{path}/edit");

        send(
            &app,
            &person,
            ("DELETE", &path),
            &edit,
            json!({ "shown_version": "2026-01-01T00:00:00Z" }),
        )
        .await
        .assert_redirect_to(format!("/catalog/{}", product.id))
        .assert_session_has(
            "status",
            "This bottle changed after you opened the page, so it wasn't removed. This is how it is now.",
        );
        assert!(Bottle::find(bottle.id).await?.is_some());
        send(
            &app,
            &person,
            ("DELETE", &path),
            &edit,
            json!({ "shown_version": version(&bottle).await? }),
        )
        .await
        .assert_redirect_to(format!("/catalog/{}", product.id))
        .assert_session_has("status", message);
        assert_eq!(shelf_state(&person, &product).await?, before);
    }
    Ok(())
}

#[laravel::test]
async fn story_2_8_take_it_off_from_its_page(app: Application) -> laravel::Result<()> {
    let (person, product, _) = one_bottle().await?;
    let take_off = async |product: &Product, shown: &str| {
        let path = format!("/catalog/{}/shelf", product.id);
        send(&app, &person, ("DELETE", &path), "/shelf", json!({ "shown": shown })).await
    };
    take_off(&product, "owned").await.assert_session_has(
        "status",
        "Zinc Heron still has bottles or tastings. Remove those first, then you can take it out of your stash.",
    );

    let wanted = create!(Product::factory().approved() { name: "Tin Lark" }).await?;
    shelf::put_on_wishlist(&person, wanted.id, None).await?;
    take_off(&wanted, "wishlist")
        .await
        .assert_redirect_to(format!("/catalog/{}", wanted.id))
        .assert_session_has("status", "Tin Lark is off your wishlist.");
    assert_eq!(shelf_state(&person, &wanted).await?, None);

    shelf::put_on_wishlist(&person, wanted.id, None).await?;
    create!(Tasting::factory() { user: &person, product: &wanted }).await?;
    take_off(&wanted, "wishlist")
        .await
        .assert_session_has("status", "Tin Lark is off your wishlist, and under Tasted now.");
    take_off(&wanted, "nonsense").await.assert_invalid(&["shown"]);
    assert_eq!(shelf_state(&person, &wanted).await?, Some(Tasted));
    Ok(())
}

#[laravel::test]
async fn sec_bottle_pages_need_a_login(app: Application) -> laravel::Result<()> {
    let (_, product, bottle) = one_bottle().await?;
    for path in [
        format!("/bottles/{}/edit", bottle.id),
        format!("/catalog/{}/shelf/create", product.id),
    ] {
        app.get(&path).await.assert_redirect_to("/login");
    }
    app.delete(format!("/bottles/{}", bottle.id))
        .await
        .assert_redirect_to("/login");
    assert!(Bottle::find(bottle.id).await?.is_some());
    Ok(())
}

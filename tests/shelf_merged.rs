//! What a page of a bourbon that was merged into another one meanwhile can still do: nothing, and it says so.

mod common;

use app::models::{Product, ProductStatus, User};
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use serde_json::json;

use common::{person_and_bourbon, send, shelf_state};

const NOTHING_CHANGED: &str = "That bourbon was a duplicate, so nothing was changed. This is the one we kept.";

/// Someone, the bourbon that was kept, and the one that's gone.
async fn merged() -> laravel::Result<(User, Product, Product)> {
    let (person, kept) = person_and_bourbon().await?;
    let gone = create!(Product::factory() { status: ProductStatus::Merged, merged_into: &kept }).await?;
    Ok((person, kept, gone))
}

#[laravel::test]
async fn story_a_1_adding_to_a_merged_bourbon_leads_to_the_kept_ones_form(app: Application) -> laravel::Result<()> {
    let (person, kept, gone) = merged().await?;
    let form = format!("/catalog/{}/shelf/create", gone.id);
    app.get(&form)
        .acting_as(&person)
        .await
        .assert_redirect_to(format!("/catalog/{}", gone.id));

    let path = format!("/catalog/{}/shelf", gone.id);
    send(&app, &person, ("POST", &path), &form, json!({ "state": "owned" }))
        .await
        .assert_redirect_to(format!("/catalog/{}/shelf/create", kept.id))
        .assert_invalid_messages(&[(
            "form",
            "That bourbon was a duplicate, so your bottle wasn't saved. This is the one we kept. Save again to add it \
             here.",
        )]);
    assert_eq!(person.bottles().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn story_a_1_the_buttons_of_a_merged_bourbon_say_nothing_changed(app: Application) -> laravel::Result<()> {
    let (person, kept, gone) = merged().await?;
    let path = format!("/catalog/{}/shelf", gone.id);
    for (method, form) in [
        ("POST", json!({ "state": "wishlist" })),
        (
            "POST",
            json!({ "state": "tasted", "shown": "wishlist", "stay": "true" }),
        ),
        ("DELETE", json!({ "shown": "wishlist" })),
    ] {
        send(&app, &person, (method, &path), "/shelf?tab=wishlist", form)
            .await
            .assert_redirect_to(format!("/catalog/{}", kept.id))
            .assert_session_has("status", NOTHING_CHANGED);
    }
    assert_eq!(shelf_state(&person, &kept).await?, None);
    Ok(())
}

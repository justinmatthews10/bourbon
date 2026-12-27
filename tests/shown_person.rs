//! Someone else logged in from another tab while a page stayed open. Nothing done on that page is saved for anyone.

mod common;

use app::http::middleware::SHOWN_PERSON;
use app::models::ShelfState::{Owned, Wishlist};
use app::models::{Bottle, BottleStatus, Product, ShelfSort, Submission, User};
use app::stash::{NewBottles, shelf};
use laravel::prelude::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use common::{add_bottles, person_and_bourbon, shelf_state, suggestion};

const OTHER_ACCOUNT: &str =
    "You're logged in to a different account now, so nothing was changed. Check that this is the right one.";

/// Sends a page's form with `shown` as the person that page was about.
async fn send_shown(app: &Application, person: &User, shown: Option<&str>, request: (&str, &str, Value)) {
    let (method, path, form) = request;
    let request = match method {
        "PUT" => app.put(path),
        "DELETE" => app.delete(path),
        _ => app.post(path),
    };
    let mut request = request
        .acting_as(person)
        .header("x-inertia", "true")
        .header("content-type", "application/json");
    if let Some(shown) = shown {
        request = request.header(SHOWN_PERSON, shown);
    }
    request
        .body(form.to_string())
        .await
        .assert_redirect_to("/shelf")
        .assert_session_has("status", OTHER_ACCOUNT);
}

/// The other person's id, none at all, and nonsense.
fn wrong_people(other: &User) -> [Option<String>; 4] {
    [
        Some(other.id.to_string()),
        None,
        Some(String::new()),
        Some("me".to_owned()),
    ]
}

#[laravel::test]
async fn sec_a_page_of_someone_else_adds_nothing(app: Application) -> laravel::Result<()> {
    let (alex, product) = person_and_bourbon().await?;
    let sam = User::factory().create().await?;
    let shelf = format!("/catalog/{}/shelf", product.id);
    let tastings = format!("/catalog/{}/tastings", product.id);
    let rating = json!({ "stars": "4", "tasted_on": "2026-03-07", "nose": "Alex's private note" });

    for shown in wrong_people(&alex) {
        for (path, form) in [
            (&tastings, rating.clone()),
            // Nothing in it is checked first: what Alex typed must not come back to Sam with a message about it.
            (&tastings, json!({ "stars": "9", "nose": "Alex's private note" })),
            (&shelf, json!({ "state": "owned", "store": "Alex's shop" })),
            (&shelf, json!({ "state": "wishlist" })),
            (&shelf, json!({ "state": "tasted", "stay": "true" })),
        ] {
            send_shown(&app, &sam, shown.as_deref(), ("POST", path, form)).await;
        }
    }

    assert_eq!(sam.tastings().count().await?, 0);
    assert_eq!(sam.bottles().count().await?, 0);
    assert_eq!(shelf_state(&sam, &product).await?, None);
    assert_eq!(shelf_state(&alex, &product).await?, None);
    Ok(())
}

#[laravel::test]
async fn sec_a_page_of_someone_else_changes_nothing(app: Application) -> laravel::Result<()> {
    let (alex, product) = person_and_bourbon().await?;
    let sam = User::factory().create().await?;
    let bottle = add_bottles(&sam, &product, &NewBottles::default()).await?.remove(0);
    let wanted = Product::factory().approved().create().await?;
    shelf::put_on_wishlist(&sam, wanted.id, None).await?;
    let version = serde_json::to_value(Bottle::find_or_fail(bottle.id).await?.updated_at)?;
    let path = format!("/bottles/{}", bottle.id);
    let status = format!("{path}/status");
    let shelf = format!("/catalog/{}/shelf", wanted.id);

    for shown in wrong_people(&alex) {
        for (method, path, form) in [
            (
                "PUT",
                &path,
                json!({ "shown_version": version, "store": "Alex's shop" }),
            ),
            ("DELETE", &path, json!({ "shown_version": version })),
            (
                "PUT",
                &status,
                json!({ "status": "open", "shown": "sealed", "on": "2026-04-01" }),
            ),
            ("DELETE", &status, json!({ "shown": "open" })),
            ("DELETE", &shelf, json!({ "shown": "wishlist" })),
            ("PUT", &"/shelf/sort".to_owned(), json!({ "sort": "proof" })),
            ("PUT", &"/tastings/1".to_owned(), json!({ "stars": "4" })),
            ("DELETE", &"/tastings/1".to_owned(), json!({})),
        ] {
            send_shown(&app, &sam, shown.as_deref(), (method, path, form)).await;
        }
    }

    let now = Bottle::find_or_fail(bottle.id).await?;
    assert_eq!((now.status, now.store), (BottleStatus::Sealed, None));
    assert_eq!(shelf_state(&sam, &product).await?, Some(Owned));
    assert_eq!(shelf_state(&sam, &wanted).await?, Some(Wishlist));
    assert_eq!(User::find_or_fail(sam.id).await?.shelf_sort, ShelfSort::RecentlyAdded);
    Ok(())
}

#[laravel::test]
async fn sec_a_page_of_someone_else_suggests_nothing(app: Application) -> laravel::Result<()> {
    let alex = User::factory().create().await?;
    let sam = User::factory().create().await?;
    for shown in wrong_people(&alex) {
        // One that would be saved, and one with a mistake: what Alex typed must not come back to Sam with a message.
        for changes in [json!({}), json!({ "proof": "lots" })] {
            let request = ("POST", "/suggestions", suggestion(changes));
            send_shown(&app, &sam, shown.as_deref(), request).await;
        }
    }
    assert_eq!(Submission::query().count().await?, 0);
    Ok(())
}

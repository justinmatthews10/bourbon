// Each test file compiles its own copy of this and uses only part of it.
#![allow(dead_code)]

pub mod analytics;
pub mod friends;
pub mod photos;

use app::http::middleware::SHOWN_PERSON;
use app::models::{Bottle, Product, Release, Role, ShelfEntry, ShelfState, Submission, User};
use app::stash::{NewBottles, bottles, shelf};
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::{MakesHttpRequests, TestResponse};
use laravel::validation::InvalidInput;
use serde_json::Value;

/// Where the session keeps the message for the panel after adding bottles.
pub const ADDED: &str = "inertia.flash_data.added.message";

pub const PASSWORD: &str = "copper kettle on the porch";

pub async fn user_with_password(email: &str) -> laravel::Result<User> {
    create!(User::factory() { name: "Sam Porter", email: email, password: PASSWORD }).await
}

/// Logs in with "Keep me logged in" ticked.
pub async fn log_in(app: &Application, email: &str, password: &str) -> TestResponse {
    app.post("/login")
        .form([("email", email), ("password", password), ("remember", "true")])
        .await
}

pub async fn admin() -> laravel::Result<User> {
    create!(User::factory() { role: Role::Admin }).await
}

/// The bourbon as it is in the database now.
pub async fn stored(product: &Product) -> laravel::Result<Product> {
    let releases = Product::releases.query(|releases| releases.order_by(Release::id));
    let query = Product::query().with((Product::aliases, releases, Product::submission));
    query.find_or_fail(product.id).await
}

pub async fn suggested_by(person: &User, product: &Product) -> laravel::Result<Submission> {
    create!(Submission::factory() { product: product, submitter: person }).await
}

/// What an admin's page sends along to show which state of the entry it's about.
pub async fn version(product: &Product) -> laravel::Result<String> {
    let version = serde_json::to_value(stored(product).await?.updated_at)?;
    Ok(version.as_str().unwrap_or_default().to_owned())
}

/// The review form filled in with a valid bourbon, with `changes` on top. A `Null` leaves the field out.
pub async fn review_form(product: &Product, changes: Value) -> laravel::Result<Value> {
    let mut form = serde_json::json!({
        "shown_version": version(product).await?,
        "name": "Tin Weathervane",
        "brand": "Tin Weathervane",
        "distillery_name": "Made-Up Hollow",
        "styles": ["bourbon"],
        "proof": "90",
        "availability": "wide",
    });
    for (field, value) in changes.as_object().cloned().unwrap_or_default() {
        form[field] = value;
    }
    if let Some(fields) = form.as_object_mut() {
        fields.retain(|_, value| !value.is_null());
    }
    Ok(form)
}

/// Sends JSON the way the pages do: a mistake redirects back to the page it was made on.
pub async fn submit(app: &Application, admin: &User, method: &str, path: &str, form: &Value) -> TestResponse {
    send(app, admin, (method, path), "/admin/catalog", form.clone()).await
}

/// Sends the "Add a missing bourbon" form the way its page does: a valid made-up bourbon, with `changes` on top.
pub async fn suggest(app: &Application, person: &User, changes: Value) -> TestResponse {
    app.post("/suggestions")
        .acting_as(person)
        .from("/suggestions/create")
        .header("x-inertia", "true")
        .header(SHOWN_PERSON, person.id.to_string())
        .header("content-type", "application/json")
        .body(suggestion(changes).to_string())
        .await
}

pub fn suggestion(changes: Value) -> Value {
    let mut form = serde_json::json!({
        "name": "Zinc Heron",
        "brand": "Zinc Heron",
        "distillery_name": "Made-Up Hollow",
        "proof": "95.5",
        "age_years": "",
    });
    for (field, value) in changes.as_object().cloned().unwrap_or_default() {
        form[field] = value;
    }
    form
}

/// Adds bottles the way the app does, and returns them.
pub async fn add_bottles(person: &User, product: &Product, new: &NewBottles) -> laravel::Result<Vec<Bottle>> {
    let added = bottles::add(person, product.id, new).await?;
    Ok(added.map(|added| added.bottles).unwrap_or_default())
}

/// Someone new, and a bourbon in the catalog that isn't on their shelf.
pub async fn person_and_bourbon() -> laravel::Result<(User, Product)> {
    let person = User::factory().create().await?;
    let product = create!(Product::factory().approved() { name: "Zinc Heron" }).await?;
    Ok((person, product))
}

/// Puts a bourbon that isn't on the shelf there the way the app does: for Owned, with one sealed bottle.
pub async fn put_on_shelf(person: &User, product: &Product, state: Option<ShelfState>) -> laravel::Result<()> {
    match state {
        Some(ShelfState::Wishlist) => shelf::put_on_wishlist(person, product.id, None).await.map(drop),
        Some(ShelfState::Tasted) => shelf::mark_tasted(person, product.id, None).await.map(drop),
        Some(ShelfState::Owned) => add_bottles(person, product, &NewBottles::default()).await.map(drop),
        None => Ok(()),
    }
}

pub async fn add_one(person: &User, product: &Product) -> laravel::Result<Bottle> {
    Ok(add_bottles(person, product, &NewBottles::default()).await?.remove(0))
}

/// Removes the bottle from a page that shows it as it is now.
pub async fn remove(person: &User, bottle: &Bottle) -> laravel::Result<Option<ShelfState>> {
    let shown = Bottle::find_or_fail(bottle.id).await?.updated_at;
    let removed = bottles::remove(person, bottle.id, Some(shown)).await?;
    let removed = removed.ok_or_else(|| laravel::Error::msg("nothing was removed"))?;
    assert_eq!(removed.product_id, bottle.product_id);
    Ok(removed.state)
}

/// `None` if the bourbon isn't on the person's shelf.
pub async fn shelf_state(person: &User, product: &Product) -> laravel::Result<Option<ShelfState>> {
    let entries = person.shelf_entries().filter(ShelfEntry::product_id.eq(product.id));
    Ok(entries.first().await?.map(|entry| entry.state))
}

/// Fails unless `result` was refused with exactly this message for this field.
pub fn assert_refused<T>(result: laravel::Result<T>, field: &str, message: &str) {
    let error = result.err();
    let problems = error.as_ref().and_then(|error| error.downcast_ref::<InvalidInput>());
    let expected = InvalidInput::new().with(field, message);
    assert_eq!(problems.map(InvalidInput::errors), Some(expected.errors()), "{error:?}");
}

/// Fails unless `result` is the error that shows as a "not found" page.
pub fn assert_not_found<T>(result: laravel::Result<T>) {
    let error = result.err();
    let status = error.as_ref().map(|error| error.status().as_u16());
    assert_eq!(status, Some(404), "{error:?}");
}

/// Sends JSON the way the pages do, from `page`: a mistake or a `Redirect::back` goes back there.
pub async fn send(
    app: &Application,
    person: &User,
    (method, path): (&str, &str),
    page: &str,
    form: Value,
) -> TestResponse {
    let request = match method {
        "PUT" => app.put(path),
        "DELETE" => app.delete(path),
        _ => app.post(path),
    };
    request
        .acting_as(person)
        .from(page)
        .header("x-inertia", "true")
        .header(SHOWN_PERSON, person.id.to_string())
        .header("content-type", "application/json")
        .body(form.to_string())
        .await
}

/// Sends the rating form the way its page does, with 3.5 stars on a day in the past and `changes` on top.
pub async fn send_rating(app: &Application, person: &User, method: &str, path: &str, changes: Value) -> TestResponse {
    let mut form = serde_json::json!({ "stars": "3.5", "tasted_on": "2026-03-07" });
    for (field, value) in changes.as_object().cloned().unwrap_or_default() {
        form[field] = value;
    }
    submit(app, person, method, path, &form).await
}

/// Someone's tastings of a bourbon as its page lists them.
pub async fn shown_tastings(app: &Application, person: &User, product: &Product) -> Value {
    let mut tastings = Value::Null;
    app.get(format!("/catalog/{}", product.id))
        .acting_as(person)
        .await
        .assert_ok()
        .assert_inertia()
        .satisfies("tastings", |shown: Value| {
            tastings = shown;
            true
        });
    tastings
}

pub async fn bourbon(name: &str) -> laravel::Result<Product> {
    create!(Product::factory().approved() { name: name }).await
}

/// The names on a page of the stash, from top to bottom.
pub async fn shown_names(app: &Application, person: &User, path: &str) -> Vec<String> {
    let mut names = Vec::new();
    app.get(path)
        .acting_as(person)
        .await
        .assert_ok()
        .assert_inertia()
        .satisfies("bourbons.data", |rows: Vec<Value>| {
            names = rows
                .iter()
                .filter_map(|row| row["name"].as_str().map(str::to_owned))
                .collect();
            true
        });
    names
}

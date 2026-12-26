// Each test file compiles its own copy of this and uses only part of it.
#![allow(dead_code)]

use app::models::{Product, Release, Role, Submission, User};
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::{MakesHttpRequests, TestResponse};
use serde_json::Value;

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
    let request = if method == "PUT" { app.put(path) } else { app.post(path) };
    request
        .acting_as(admin)
        .from("/admin/catalog")
        .header("x-inertia", "true")
        .header("content-type", "application/json")
        .body(form.to_string())
        .await
}

/// Sends the "Add a missing bourbon" form the way its page does: a valid made-up bourbon, with `changes` on top.
pub async fn suggest(app: &Application, person: &User, changes: Value) -> TestResponse {
    app.post("/suggestions")
        .acting_as(person)
        .from("/suggestions/create")
        .header("x-inertia", "true")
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

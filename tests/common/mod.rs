// Each test file compiles its own copy of this and uses only part of it.
#![allow(dead_code)]

use app::models::User;
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::{MakesHttpRequests, TestResponse};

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

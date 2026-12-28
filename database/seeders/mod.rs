pub mod analytics_shelf;
mod catalog;
mod friends;
mod review_queue;
mod stash;

use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Role, User};

pub use catalog::catalog;

/// Local, CI and e2e data only. Never run against staging or production.
/// Test-only logins (password "password") are listed in `.env.example`.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // Staging and production both run as `production`. These logins have a public password.
    if laravel::config().app.env.is_production() {
        return Err(laravel::Error::msg("demo data is never seeded in production"));
    }

    // `demo` owns the demo shelf and has three friends (`friends`). `demo2` is the second user for ownership checks, and
    // nobody's friend.
    // `stats` has a shelf that fills every chart (`analytics_shelf`).
    // `admin` is the only admin.
    create!(User::factory() { name: "Demo User", email: "demo@example.test", username: "demo_user" }).await?;
    create!(User::factory() { name: "Second Demo User", email: "demo2@example.test" }).await?;
    create!(User::factory() {
        name: "Admin User",
        email: "admin@example.test",
        role: Role::Admin
    })
    .await?;
    catalog().await?;
    review_queue::seed().await?;
    let demo = User::first_where(User::email.eq("demo@example.test"))
        .await?
        .ok_or_else(|| laravel::Error::msg("the demo person is missing"))?;
    stash::seed(&demo).await?;
    friends::seed(&demo).await?;
    analytics_shelf::seed().await?;
    Ok(())
}

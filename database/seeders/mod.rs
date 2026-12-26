mod catalog;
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

    // `demo` owns the demo shelf. `demo2` is the second user for ownership checks.
    // `admin` is the only admin.
    for (name, email) in [
        ("Demo User", "demo@example.test"),
        ("Second Demo User", "demo2@example.test"),
    ] {
        create!(User::factory() { name: name, email: email }).await?;
    }
    create!(User::factory() {
        name: "Admin User",
        email: "admin@example.test",
        role: Role::Admin
    })
    .await?;
    catalog().await?;
    review_queue::seed().await?;
    stash::seed().await?;
    Ok(())
}

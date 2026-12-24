use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;

/// Local, CI and e2e data only. Never run against staging or production.
/// Test-only logins (password "password") are listed in `.env.example`.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // Staging and production both run as `production`. These logins have a public password.
    if laravel::config().app.env.is_production() {
        return Err(laravel::Error::msg("demo data is never seeded in production"));
    }

    // `demo` owns the demo shelf (Phase 4). `demo2` is the second user for ownership checks.
    // `admin` gets the admin flag in Phase 2 (story A.0).
    for (name, email) in [
        ("Demo User", "demo@example.test"),
        ("Second Demo User", "demo2@example.test"),
        ("Admin User", "admin@example.test"),
    ] {
        create!(User::factory() { name: name, email: email }).await?;
    }
    Ok(())
}

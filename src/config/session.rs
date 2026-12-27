use laravel::config::session::{Driver, Session};
use laravel::config::{self, Env};

/// The framework's own default keeps the session in the browser's cookie, where logging out can't end a copy of it.
/// The Dockerfile sets the database for the hosted app. This keeps it that way if the setting ever goes missing.
#[config::section]
fn session(env: &Env) -> Session {
    Session {
        driver: env.get("SESSION_DRIVER").unwrap_or(Driver::Database),
        ..Session::from_env(env)
    }
}

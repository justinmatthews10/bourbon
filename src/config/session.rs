use laravel::config::session::{Driver, Session};
use laravel::config::{self, Env};

/// The framework's own default keeps the session in the browser's cookie, where logging out or changing a password can't
/// end it anywhere else. So a missing setting must never mean that.
#[config::section]
fn session(env: &Env) -> Session {
    Session {
        driver: env.get("SESSION_DRIVER").unwrap_or(Driver::Database),
        ..Session::from_env(env)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sec_sessions_stay_on_the_server_without_a_setting() {
        assert_eq!(session(&Env::default()).driver, Driver::Database);
    }
}

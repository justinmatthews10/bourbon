use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    // Tests get their own database so they never wipe local dev data. CI uses the same credentials.
    // Each copy made by bin/worktree sets its own.
    let database_url = std::env::var("TEST_DATABASE_URL")
        .unwrap_or_else(|_| "postgres://bourbon:bourbon@127.0.0.1:5432/bourbon_test".to_owned());

    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_NAME", "Bourbon Rack"),
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            // The storage stand-in from compose.yaml, whatever `.env` says, so no test can reach real storage.
            ("AWS_ACCESS_KEY_ID", "local-test-key"),
            ("AWS_SECRET_ACCESS_KEY", "local-test-secret"),
            ("AWS_DEFAULT_REGION", "auto"),
            ("AWS_BUCKET", "bourbon-private"),
            ("AWS_ENDPOINT", "http://127.0.0.1:8333"),
            ("AWS_USE_PATH_STYLE_ENDPOINT", "true"),
            ("AWS_PREFIX", "tests"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("DATABASE_URL", &database_url),
            ("FILESYSTEM_DISK", "local"),
            ("FEATURE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .refresh_database()
}

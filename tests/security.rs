use laravel::testing::prelude::*;

#[laravel::test]
async fn sec_security_headers(app: Application) {
    // The error page needs them as much as a normal one.
    for (path, response) in [
        ("/", app.get("/").await),
        ("/no-such-page", app.get("/no-such-page").await),
        ("POST /", app.post("/").await),
    ] {
        let header = |name: &str| response.header(name).unwrap_or_default().to_owned();

        let policy = header("content-security-policy");
        assert!(policy.contains("script-src 'nonce-"), "{path}: {policy}");
        assert!(policy.contains("object-src 'none'"), "{path}: {policy}");
        assert!(!policy.contains("unsafe"), "{path}: {policy}");
        assert_eq!(header("referrer-policy"), "strict-origin-when-cross-origin", "{path}");
        assert_eq!(header("x-content-type-options"), "nosniff", "{path}");
        assert_eq!(header("x-frame-options"), "SAMEORIGIN", "{path}");
    }
}

#[laravel::test]
async fn sec_session_cookie_flags() {
    let app = app::testing::configure()
        .with_env("SESSION_SECURE_COOKIE", "true")
        .create();
    let response = app.get("/").await;
    let cookies = response.headers().get_all("set-cookie").iter();
    let cookie = cookies
        .filter_map(|cookie| cookie.to_str().ok())
        .map(str::to_lowercase)
        .find(|cookie| cookie.contains("session="))
        .unwrap_or_default();

    for flag in ["session=", "secure", "httponly", "samesite=lax"] {
        assert!(cookie.contains(flag), "{flag} missing from {cookie}");
    }
}

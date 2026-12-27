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

/// Photos go straight between the browser and our own bucket. Nothing else outside the app is allowed.
#[laravel::test]
async fn sec_policy_allows_only_our_photo_storage() {
    let policy_with = async |settings: [(&'static str, &'static str); 3]| {
        let app = app::testing::configure().with_envs(settings).create();
        let response = app.get("/").await;
        let policy = response
            .header("content-security-policy")
            .unwrap_or_default()
            .to_owned();
        policy
            .split("; ")
            .filter(|rule| rule.contains("://"))
            .collect::<Vec<_>>()
            .join("; ")
    };
    let bucket = |name, path_style| {
        [
            ("AWS_BUCKET", name),
            ("AWS_ENDPOINT", "https://made-up.example"),
            ("AWS_USE_PATH_STYLE_ENDPOINT", path_style),
        ]
    };

    for (settings, allowed) in [
        (bucket("bottles", "true"), "https://made-up.example/bottles/"),
        (bucket("bottles", "false"), "https://bottles.made-up.example/"),
    ] {
        let expected = format!("img-src 'self' data: blob: {allowed}; connect-src 'self' {allowed}");
        assert_eq!(policy_with(settings).await, expected);
    }
    assert_eq!(policy_with(bucket("", "true")).await, "");
}

use laravel::prelude::*;
use laravel::testing::prelude::*;

fn app_showing_the_client(trust_hosting_proxy: &str) -> Application {
    app::testing::configure()
        .with_env("TRUST_HOSTING_PROXY", trust_hosting_proxy)
        .with_routing(|routing, _| {
            routing.web(|route: &mut Router| {
                route.get("/_client", async |request: Request| request.ip().to_string());
            });
        })
        .create()
}

/// Cloud Run ends TLS in front of the app. Login throttling counts by client address, so
/// there the app must see the visitor, not Google's proxy.
#[laravel::test]
async fn harness_the_client_is_seen_behind_the_hosting_proxy() {
    app_showing_the_client("true")
        .get("/_client")
        .with_ip([169, 254, 1, 1])
        // The first address is whatever the client claimed; only the last was added by the proxy.
        .header("x-forwarded-for", "198.51.100.1, 203.0.113.7")
        .await
        .assert_ok()
        .assert_see("203.0.113.7")
        .assert_dont_see("198.51.100.1");
}

#[laravel::test]
async fn harness_forwarded_addresses_are_ignored_by_default() {
    app_showing_the_client("false")
        .get("/_client")
        .with_ip([169, 254, 1, 1])
        .header("x-forwarded-for", "203.0.113.7")
        .await
        .assert_ok()
        .assert_see("169.254.1.1");
}

/// Reset emails build their link from the request's host, so a forged one would send people elsewhere.
#[laravel::test]
async fn sec_forged_hosts_refused_in_production() {
    // Not `testing::configure()`: the host check is off in the testing environment.
    let app = app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "production"),
            ("APP_URL", "https://bourbon.example"),
            ("TRUST_HOSTING_PROXY", "true"),
            ("HOSTING_HOST", "hosted.example"),
            ("CACHE_STORE", "memory"),
            ("SESSION_DRIVER", "memory"),
        ])
        .create();

    for host in ["bourbon.example", "candidate---hosted.example"] {
        app.get("/forgot-password").header("host", host).await.assert_ok();
    }
    app.get("/forgot-password")
        .header("host", "hosted.example")
        .await
        .assert_redirect_to("https://bourbon.example/forgot-password");
    app.get("/forgot-password")
        .header("host", "evil.example")
        .await
        .assert_status(400);
    app.get("/forgot-password")
        .header("host", "bourbon.example")
        .header("x-forwarded-host", "evil.example")
        .await
        .assert_status(400);
}

const FRONT_KEY: &str = "a key only the two sides know";

fn app_behind_our_own_address() -> Application {
    app::testing::configure()
        .with_envs([
            ("APP_URL", "https://bourbon.example"),
            ("TRUST_HOSTING_PROXY", "true"),
            ("HOSTING_HOST", "hosted.example"),
            ("FRONT_KEY", FRONT_KEY),
        ])
        .create()
}

/// Behind our own address everyone comes from Cloudflare, so without this one visitor could lock all others out.
#[laravel::test]
async fn sec_visitors_behind_our_own_address_have_their_own_limits() {
    let app = app_behind_our_own_address();
    let register = async |visitor: &str, key: &str| {
        app.post("/register")
            .header("host", "bourbon.example")
            .header("x-forwarded-for", "198.51.100.200")
            .header("x-visitor-address", visitor)
            .header("x-front-key", key)
            .await
    };
    for _ in 0..20 {
        register("2001:db8:1:2::1", FRONT_KEY).await.assert_redirect();
    }
    // The same home network, then another one.
    register("2001:db8:1:2::ffff", FRONT_KEY).await.assert_status(429);
    register("2001:db8:1:3::1", FRONT_KEY).await.assert_redirect();
    register("203.0.113.7", FRONT_KEY).await.assert_redirect();
}

#[laravel::test]
async fn sec_a_visitor_cannot_claim_an_address_without_the_key() {
    let app = app_behind_our_own_address();
    let register = async |visitor: String| {
        app.post("/register")
            .header("host", "hosted.example")
            .header("x-forwarded-for", "198.51.100.200")
            .header("x-visitor-address", visitor)
            .header("x-front-key", "a guess")
            .await
    };
    for number in 0..20 {
        register(format!("203.0.113.{number}")).await.assert_redirect();
    }
    register("203.0.113.99".into()).await.assert_status(429);
}

#[laravel::test]
async fn harness_visits_to_the_hosting_address_go_to_our_own() {
    let app = app_behind_our_own_address();
    app.get("/login?from=old")
        .header("host", "hosted.example")
        .await
        .assert_redirect_to("https://bourbon.example/login?from=old");
    for host in ["bourbon.example", "candidate---hosted.example"] {
        app.get("/login").header("host", host).await.assert_ok();
    }
    app.get("/login")
        .header("host", "hosted.example")
        .header("x-front-key", FRONT_KEY)
        .await
        .assert_ok();
    app.get("/up").header("host", "hosted.example").await.assert_ok();
}

#[laravel::test]
async fn harness_the_hosting_address_stays_when_it_is_the_only_one() {
    app::testing::configure()
        .with_envs([
            ("APP_URL", "https://hosted.example"),
            ("HOSTING_HOST", "hosted.example"),
        ])
        .create()
        .get("/login")
        .header("host", "hosted.example")
        .await
        .assert_ok();
}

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

    for host in ["bourbon.example", "hosted.example", "candidate---hosted.example"] {
        app.get("/forgot-password").header("host", host).await.assert_ok();
    }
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

mod common;

use app::models::User;
use laravel::auth::social::{self, Provider};
use laravel::hash::PasswordHash;
use laravel::http::client;
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::civil::Date;
use laravel::time::{Dates, ToSpan};

use common::PASSWORD;

const EMAIL: &str = "sam@gmail.com";
const CALLBACK: &str = "/auth/google/callback";

fn born(years_ago: i64) -> String {
    let today: Date = laravel::now().in_tz("America/New_York").unwrap().date();
    today.minus(years_ago.years()).to_string()
}

fn sam() -> social::FakeUser {
    social::User::fake("google-123")
        .name("Sam Porter")
        .verified_email("Sam@Gmail.com")
}

async fn give_date_of_birth(app: &Application, callback: &TestResponse, date: String) -> TestResponse {
    app.post("/register/google")
        .with_cookies_from(callback)
        .form([("date_of_birth", date), ("shown_email", EMAIL.to_owned())])
        .await
}

#[laravel::test]
async fn story_0_2_google_asks_dob(app: Application) -> laravel::Result<()> {
    let google = social::fake().with(Provider::GOOGLE, sam());
    app.get("/auth/google/redirect").await.assert_redirect();
    google.assert_redirected(Provider::GOOGLE);

    let callback = app.get(CALLBACK).await;
    callback.assert_redirect_to("/register/google").assert_guest();
    assert_eq!(User::query().count().await?, 0);
    app.get("/register/google")
        .with_cookies_from(&callback)
        .await
        .assert_inertia()
        .component("auth/GoogleRegister")
        .equals("account", json!({ "name": "Sam Porter", "email": EMAIL }));

    let done = give_date_of_birth(&app, &callback, born(30)).await;

    let user = User::query().filter(User::email.eq(EMAIL)).first_or_fail().await?;
    done.assert_redirect_to("/shelf").assert_authenticated_as(&user);
    assert_eq!(user.name, "Sam Porter");
    assert_eq!(user.google_id.as_deref(), Some("google-123"));
    assert_eq!(user.date_of_birth.map(|date| date.to_string()), Some(born(30)));
    assert!(user.email_verified_at.is_some());
    assert!(user.password.is_none());
    Ok(())
}

#[laravel::test]
async fn story_0_2_google_under_21_rejected(app: Application) -> laravel::Result<()> {
    let _google = social::fake().with(Provider::GOOGLE, sam());
    let callback = app.get(CALLBACK).await;

    give_date_of_birth(&app, &callback, born(20))
        .await
        .assert_invalid_messages(&[("date_of_birth", "You must be 21 or older to use Bourbon Rack.")])
        .assert_guest();
    assert_eq!(User::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn story_0_2_google_returning_user_logs_in(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: EMAIL, google_id: "google-123" }).await?;
    let changed_email = social::User::fake("google-123").verified_email("new@example.test");
    let _google = social::fake().with(Provider::GOOGLE, changed_email);

    // Google's id is what counts, and the page they first asked for is where they land.
    let guest = app.get("/shelf?sort=name").await;
    app.get(CALLBACK)
        .with_cookies_from(&guest)
        .await
        .assert_redirect_contains("/shelf?sort=name")
        .assert_authenticated_as(&user);
    assert_eq!(User::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn story_0_2_google_cancel_returns_to_login(app: Application) {
    let _google = social::fake().denied(Provider::GOOGLE);

    let cancelled = app.get(CALLBACK).await;
    cancelled.assert_redirect_to("/login").assert_guest();
    app.get("/login")
        .with_cookies_from(&cancelled)
        .await
        .assert_inertia()
        .equals("status", "Google login was cancelled.");
}

#[laravel::test]
async fn story_0_2_google_button_only_when_configured() {
    for (id, secret, shown) in [("", "", false), ("test-client", "test-secret", true)] {
        let app = app::testing::configure()
            .with_envs([("GOOGLE_CLIENT_ID", id), ("GOOGLE_CLIENT_SECRET", secret)])
            .create();
        for page in ["/login", "/register"] {
            app.get(page).await.assert_inertia().equals("google_login", shown);
        }
    }
}

#[laravel::test]
async fn story_0_2_google_step_without_a_google_login(app: Application) {
    app.get("/register/google").await.assert_redirect_to("/register");
    app.post("/register/google")
        .form([("date_of_birth", born(30))])
        .await
        .assert_redirect_to("/register")
        .assert_guest();
}

/// The email was taken while the date of birth page was open.
#[laravel::test]
async fn story_0_2_google_email_taken_meanwhile(app: Application) -> laravel::Result<()> {
    let _google = social::fake().with(Provider::GOOGLE, sam());
    let callback = app.get(CALLBACK).await;
    create!(User::factory() { email: EMAIL }).await?;

    give_date_of_birth(&app, &callback, born(30))
        .await
        .assert_redirect_to("/login")
        .assert_guest();
    assert_eq!(User::query().count().await?, 1);
    Ok(())
}

/// A callback nobody here started, such as a link an attacker sends to log you in to their account.
#[laravel::test]
async fn sec_google_state_mismatch_rejected() {
    let app = app::testing::configure()
        .with_envs([
            ("GOOGLE_CLIENT_ID", "test-client"),
            ("GOOGLE_CLIENT_SECRET", "test-secret"),
        ])
        .create();
    app.scope(async || {
        let http = client::fake();

        app.get("/auth/google/callback?code=stolen&state=made-up")
            .await
            .assert_redirect_to("/login")
            .assert_guest();
        http.assert_sent_count(0);
    })
    .await;
}

#[laravel::test]
async fn sec_google_unverified_email_not_linked(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: EMAIL }).await?;
    let unverified = social::User::fake("google-123").unverified_email(EMAIL);
    let _google = social::fake().with(Provider::GOOGLE, unverified);

    app.get(CALLBACK).await.assert_redirect_to("/login").assert_guest();
    let user = User::query().first_or_fail().await?;
    assert!(user.google_id.is_none() && user.password.is_some());
    Ok(())
}

/// Someone may have signed up with this email and a password they chose. Google proves whose it is.
#[laravel::test]
async fn sec_google_link_clears_unverified_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory().unverified() { email: EMAIL, password: PASSWORD }).await?;
    let credentials = [("email", EMAIL), ("password", PASSWORD)];
    let earlier = app.post("/login").form(credentials).await;
    earlier.assert_redirect_to("/shelf");

    let _google = social::fake().with(Provider::GOOGLE, sam());
    app.get(CALLBACK)
        .await
        .assert_redirect_to("/shelf")
        .assert_authenticated_as(&user)
        .assert_session_has(
            "status",
            "You now log in with Google. We removed the old password, because we never checked who set it.",
        );

    app.get("/shelf")
        .with_cookies_from(&earlier)
        .await
        .assert_redirect_to("/login");
    app.post("/login")
        .form(credentials)
        .await
        .assert_invalid(&["email"])
        .assert_guest();
    let user = User::query().first_or_fail().await?;
    assert_eq!(user.google_id.as_deref(), Some("google-123"));
    assert!(user.email_verified_at.is_some());
    Ok(())
}

#[laravel::test]
async fn sec_google_link_keeps_verified_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: EMAIL, password: PASSWORD }).await?;
    let _google = social::fake().with(Provider::GOOGLE, sam());

    let linked = app.get(CALLBACK).await;
    linked.assert_authenticated_as(&user);
    app.get("/shelf")
        .with_cookies_from(&linked)
        .await
        .assert_inertia()
        .equals("status", json!(null));
    app.post("/login")
        .form([("email", EMAIL), ("password", PASSWORD)])
        .await
        .assert_redirect_to("/shelf");
    Ok(())
}

#[laravel::test]
async fn sec_google_other_id_not_relinked(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: EMAIL, google_id: "google-first" }).await?;
    let _google = social::fake().with(Provider::GOOGLE, sam());

    app.get(CALLBACK).await.assert_redirect_to("/login").assert_guest();
    let user = User::query().first_or_fail().await?;
    assert_eq!(user.google_id.as_deref(), Some("google-first"));
    Ok(())
}

#[laravel::test]
async fn sec_google_form_cannot_change_who_signs_up(app: Application) -> laravel::Result<()> {
    let _google = social::fake().with(Provider::GOOGLE, sam());
    let callback = app.get(CALLBACK).await;

    app.post("/register/google")
        .with_cookies_from(&callback)
        .form([
            ("date_of_birth", born(30).as_str()),
            ("shown_email", EMAIL),
            ("email", "victim@example.test"),
            ("google_id", "google-999"),
            ("role", "admin"),
        ])
        .await
        .assert_redirect_to("/shelf");

    let user = User::query().first_or_fail().await?;
    assert_eq!(
        (user.email.as_str(), user.google_id.as_deref()),
        (EMAIL, Some("google-123"))
    );
    assert_eq!(user.role, app::models::Role::User);
    Ok(())
}

#[laravel::test]
async fn sec_google_pending_sign_up_expires(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let _google = social::fake().with(Provider::GOOGLE, sam());
    let callback = app.get(CALLBACK).await;

    app.travel(30.minutes());
    give_date_of_birth(&app, &callback, born(30))
        .await
        .assert_redirect_to("/register")
        .assert_guest();
    assert_eq!(User::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn sec_google_only_account_has_no_password_login(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: EMAIL, google_id: "google-123", password: None::<PasswordHash> }).await?;

    app.post("/login")
        .form([("email", EMAIL), ("password", PASSWORD)])
        .await
        .assert_invalid_messages(&[("email", "That email and password don't match an account.")])
        .assert_guest();
    Ok(())
}

/// An address outside Google may have a new owner since Google checked it.
#[laravel::test]
async fn sec_google_links_only_emails_google_runs(app: Application) -> laravel::Result<()> {
    let work = "sam@work.example";
    let user = create!(User::factory() { email: work }).await?;
    let profile = || social::User::fake("google-123").verified_email(work);

    let google = social::fake().with(Provider::GOOGLE, profile());
    app.get(CALLBACK).await.assert_redirect_to("/login").assert_guest();
    assert!(User::query().first_or_fail().await?.google_id.is_none());
    drop(google);

    let _google = social::fake().with(Provider::GOOGLE, profile().raw(json!({ "hd": "work.example" })));
    app.get(CALLBACK)
        .await
        .assert_redirect_to("/shelf")
        .assert_authenticated_as(&user);
    Ok(())
}

#[laravel::test]
async fn story_0_2_google_retry_after_a_failed_save(app: Application) -> laravel::Result<()> {
    let _google = social::fake().with(Provider::GOOGLE, sam());
    let callback = app.get(CALLBACK).await;

    laravel::db::query!("ALTER TABLE users ADD CONSTRAINT nobody_fits CHECK (name = '')")
        .statement()
        .await?;
    give_date_of_birth(&app, &callback, born(30)).await.assert_status(500);
    laravel::db::query!("ALTER TABLE users DROP CONSTRAINT nobody_fits")
        .statement()
        .await?;

    give_date_of_birth(&app, &callback, born(30))
        .await
        .assert_redirect_to("/shelf");
    Ok(())
}

#[laravel::test]
async fn story_0_2_google_problem_returns_to_login() {
    let app = app::testing::configure()
        .with_envs([
            ("GOOGLE_CLIENT_ID", "test-client"),
            ("GOOGLE_CLIENT_SECRET", "test-secret"),
        ])
        .create();

    let back = app.get("/auth/google/callback?error=server_error").await;
    back.assert_redirect_to("/login").assert_guest();
    app.get("/login")
        .with_cookies_from(&back)
        .await
        .assert_inertia()
        .equals("status", "Google login isn't working right now. Try again in a minute.");
}

#[laravel::test]
async fn sec_google_routes_throttled(app: Application) {
    for _ in 0..30 {
        app.get("/register/google").await.assert_redirect_to("/register");
    }
    app.get("/register/google").await.assert_status(429);
    app.get(CALLBACK).await.assert_status(429);
}

/// The page still shows the first account, from another tab or with Back.
#[laravel::test]
async fn sec_google_signs_up_only_the_account_shown(app: Application) -> laravel::Result<()> {
    let other = social::User::fake("google-456")
        .name("Alex Porter")
        .verified_email("alex@gmail.com");
    let _google = social::fake().with(Provider::GOOGLE, other);
    let callback = app.get(CALLBACK).await;

    let switched = give_date_of_birth(&app, &callback, born(30)).await;
    switched.assert_redirect_to("/register/google").assert_guest();
    assert_eq!(User::query().count().await?, 0);

    app.get("/register/google")
        .with_cookies_from(&switched)
        .await
        .assert_inertia()
        .equals("account", json!({ "name": "Alex Porter", "email": "alex@gmail.com" }))
        .equals(
            "status",
            "You switched Google accounts. Check that this is the right one.",
        );
    Ok(())
}

#[laravel::test]
async fn sec_google_made_up_errors_are_not_reported() {
    let app = app::testing::configure()
        .with_envs([
            ("GOOGLE_CLIENT_ID", "test-client"),
            ("GOOGLE_CLIENT_SECRET", "test-secret"),
        ])
        .create();

    app.get("/auth/google/callback?error=x&error_description=anything")
        .await
        .assert_nothing_reported();

    app.scope(async || {
        let _http = client::fake();
        let start = app.get("/auth/google/redirect").await;
        let google = start.header("location").unwrap().to_owned();
        let state = google.split("state=").nth(1).unwrap().split('&').next().unwrap();
        app.get(format!("{CALLBACK}?code=real&state={state}"))
            .with_cookies_from(&start)
            .await
            .assert_redirect_to("/login")
            .assert_reported::<social::Error>();
    })
    .await;
}

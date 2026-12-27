mod common;

use app::models::{Role, User};
use laravel::auth::Passwords;
use laravel::auth::social::{self, Provider};
use laravel::cache;
use laravel::db::{self, values};
use laravel::hash::PasswordHash;
use laravel::http::client;
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

use common::{PASSWORD, log_in, user_with_password};

const EMAIL: &str = "sam@gmail.com";
const ONLY_ADMIN: &str =
    "You're the only admin, so your account can't be deleted yet. Make someone else an admin first.";
const DELETED: &str = "Your account is deleted.";
const TOO_MANY: &str = "Too many tries. Try again in 3 minutes.";

async fn google_only_user() -> laravel::Result<User> {
    create!(User::factory() { email: EMAIL, google_id: "google-123", password: None::<PasswordHash> }).await
}

fn google() -> social::SocialFake {
    social::fake().with(Provider::GOOGLE, social::User::fake("google-123").verified_email(EMAIL))
}

async fn exists(user: &User) -> laravel::Result<bool> {
    Ok(User::find(user.id).await?.is_some())
}

#[laravel::test]
async fn story_0_3_delete_with_password(app: Application) -> laravel::Result<()> {
    let _http = client::fake();
    let user = user_with_password(EMAIL).await?;
    let login = log_in(&app, EMAIL, PASSWORD).await;

    let page = app.get("/profile/delete").with_cookies_from(&login).await;
    assert_eq!(page.header("cache-control"), Some("no-store"));
    page.assert_inertia()
        .component("Profile/Delete")
        .equals("proof", "password");

    let deleted = app
        .post("/profile/delete")
        .with_cookies_from(&login)
        .form([("shown_email", EMAIL), ("password", PASSWORD)])
        .await;
    deleted.assert_redirect_to("/login").assert_guest();
    assert!(!exists(&user).await?);

    app.get("/login")
        .with_cookies_from(&deleted)
        .await
        .assert_see("\"clearHistory\":true")
        .assert_inertia()
        .equals("status", DELETED);
    log_in(&app, EMAIL, PASSWORD)
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    app.post("/register")
        .form([
            ("name", "Sam Again"),
            ("email", EMAIL),
            ("date_of_birth", "1985-06-15"),
            ("password", PASSWORD),
        ])
        .await
        .assert_redirect_to("/shelf");
    let again = User::query().filter(User::email.eq(EMAIL)).first_or_fail().await?;
    assert_ne!(again.id, user.id);
    Ok(())
}

/// An account with both ways to log in needs the password, however recent its Google login is.
#[laravel::test]
async fn sec_delete_account_with_both_logins_needs_the_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: EMAIL, google_id: "google-123", password: PASSWORD }).await?;
    let _google = google();
    let login = app.get("/auth/google/callback").await;

    app.get("/profile/delete")
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("proof", "password");
    app.post("/profile/delete")
        .with_cookies_from(&login)
        .form([("shown_email", EMAIL)])
        .await
        .assert_invalid_messages(&[("password", "Enter your password.")]);
    assert!(exists(&user).await?);
    Ok(())
}

#[laravel::test]
async fn sec_delete_wrong_password_deletes_nothing(app: Application) -> laravel::Result<()> {
    let user = user_with_password(EMAIL).await?;

    app.post("/profile/delete")
        .from("/profile/delete")
        .acting_as(&user)
        .form([("shown_email", EMAIL), ("password", "not the password")])
        .await
        .assert_redirect_to("/profile/delete")
        .assert_invalid_messages(&[("password", "That's not your password.")]);
    assert!(exists(&user).await?);
    Ok(())
}

#[laravel::test]
async fn sec_delete_password_tries_limited_per_account(app: Application) -> laravel::Result<()> {
    let user = user_with_password(EMAIL).await?;
    let other = user_with_password("other@example.test").await?;
    let attempt = async |user: &User, address: u8, password: &'static str| {
        app.post("/profile/delete")
            .with_ip([203, 0, 113, address])
            .acting_as(user)
            .form([("shown_email", user.email.as_str()), ("password", password)])
            .await
    };
    app.freeze_time();

    // An empty password isn't a guess, so it doesn't count.
    attempt(&user, 0, "").await.assert_invalid(&["password"]);
    for address in 0..5 {
        attempt(&user, address, "not the password")
            .await
            .assert_invalid_messages(&[("password", "That's not your password.")]);
    }
    attempt(&user, 9, PASSWORD)
        .await
        .assert_invalid_messages(&[("password", TOO_MANY)]);
    assert!(exists(&user).await?);

    attempt(&other, 9, PASSWORD).await.assert_redirect_to("/login");
    app.travel(3.minutes());
    attempt(&user, 9, PASSWORD).await.assert_redirect_to("/login");
    assert_eq!(User::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn story_0_3_delete_with_recent_google_login(app: Application) -> laravel::Result<()> {
    let user = google_only_user().await?;
    let _google = google();
    app.freeze_time();
    let login = app.get("/auth/google/callback").await;

    app.travel(10.minutes());
    app.get("/profile/delete")
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("proof", "recent_google_login");
    app.post("/profile/delete")
        .with_cookies_from(&login)
        .form([("shown_email", EMAIL)])
        .await
        .assert_redirect_to("/login")
        .assert_session_has("status", DELETED)
        .assert_guest();
    assert!(!exists(&user).await?);
    Ok(())
}

#[laravel::test]
async fn story_0_3_signing_up_with_google_counts_as_a_google_login(app: Application) -> laravel::Result<()> {
    let _google = google();
    let callback = app.get("/auth/google/callback").await;
    let signed_up = app
        .post("/register/google")
        .with_cookies_from(&callback)
        .form([("date_of_birth", "1985-06-15"), ("shown_email", EMAIL)])
        .await;
    signed_up.assert_redirect_to("/shelf");

    app.post("/profile/delete")
        .with_cookies_from(&signed_up)
        .form([("shown_email", EMAIL)])
        .await
        .assert_redirect_to("/login");
    assert_eq!(User::query().count().await?, 0);
    Ok(())
}

/// Linking Google to an account whose password was never proven leaves it with only Google.
#[laravel::test]
async fn story_0_3_linking_google_counts_as_a_google_login(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory().unverified() { email: EMAIL }).await?;
    let _google = google();
    let login = app.get("/auth/google/callback").await;

    app.post("/profile/delete")
        .with_cookies_from(&login)
        .form([("shown_email", EMAIL)])
        .await
        .assert_redirect_to("/login");
    assert!(!exists(&user).await?);
    Ok(())
}

#[laravel::test]
async fn sec_delete_old_google_login_deletes_nothing(app: Application) -> laravel::Result<()> {
    let user = google_only_user().await?;
    let _google = google();
    app.freeze_time();
    let login = app.get("/auth/google/callback").await;

    app.travel(601.seconds());
    app.post("/profile/delete")
        .with_cookies_from(&login)
        .form([("shown_email", EMAIL), ("password", PASSWORD)])
        .await
        .assert_redirect_to("/profile/delete");
    assert!(exists(&user).await?);
    app.get("/profile/delete")
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("proof", "old_google_login");

    // Logging in again leads straight back here, ready to delete.
    let logged_out = app.post("/profile/delete/google-login").with_cookies_from(&login).await;
    logged_out.assert_redirect_to("/profile/delete").assert_guest();
    app.get("/shelf")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/login");
    let guest = app.get("/profile/delete").with_cookies_from(&logged_out).await;
    guest.assert_redirect_to("/login");
    let again = app.get("/auth/google/callback").with_cookies_from(&guest).await;
    again.assert_redirect_to("/profile/delete");
    app.get("/profile/delete")
        .with_cookies_from(&again)
        .await
        .assert_inertia()
        .equals("proof", "recent_google_login");
    Ok(())
}

/// A session with no Google login in it, such as one from before this was recorded.
#[laravel::test]
async fn sec_delete_unknown_google_login_deletes_nothing(app: Application) -> laravel::Result<()> {
    let user = google_only_user().await?;

    app.post("/profile/delete")
        .acting_as(&user)
        .form([("shown_email", EMAIL)])
        .await
        .assert_redirect_to("/profile/delete");
    assert!(exists(&user).await?);
    Ok(())
}

#[laravel::test]
async fn sec_google_login_again_clears_history(app: Application) -> laravel::Result<()> {
    let user = google_only_user().await?;

    let logged_out = app.post("/profile/delete/google-login").acting_as(&user).await;
    let guest = app.get("/profile/delete").with_cookies_from(&logged_out).await;
    app.get("/login")
        .with_cookies_from(&guest)
        .await
        .assert_see("\"clearHistory\":true");
    Ok(())
}

#[laravel::test]
async fn sec_delete_logs_out_every_device(app: Application) -> laravel::Result<()> {
    user_with_password(EMAIL).await?;
    let phone = log_in(&app, EMAIL, PASSWORD).await;
    let laptop = log_in(&app, EMAIL, PASSWORD).await;
    app.get("/shelf").with_cookies_from(&phone).await.assert_ok();

    app.post("/profile/delete")
        .with_cookies_from(&laptop)
        .form([("shown_email", EMAIL), ("password", PASSWORD)])
        .await
        .assert_redirect_to("/login");

    for device in [&phone, &laptop] {
        app.get("/shelf")
            .with_cookies_from(device)
            .await
            .assert_redirect_to("/login");
    }
    // Past the session's lifetime, only the "Keep me logged in" cookie is left to try.
    app.travel(5.hours());
    app.get("/shelf")
        .with_cookies_from(&phone)
        .await
        .assert_redirect_to("/login");
    Ok(())
}

async fn add_session(id: &str, user: Option<&User>) -> laravel::Result<()> {
    db::table("sessions")
        .insert(values! {
            id: id,
            user_id: user.map(|user| user.id),
            payload: "{}",
            last_activity: laravel::now(),
        })
        .await?;
    Ok(())
}

async fn session_ids() -> laravel::Result<Vec<String>> {
    db::table("sessions").order_by("id").pluck("id").await
}

#[laravel::test]
async fn story_0_3_deletes_only_your_own_records(app: Application) -> laravel::Result<()> {
    let user = user_with_password(EMAIL).await?;
    let other = user_with_password("other@example.test").await?;
    add_session("guest", None).await?;
    add_session("mine-1", Some(&user)).await?;
    add_session("mine-2", Some(&user)).await?;
    add_session("theirs", Some(&other)).await?;
    let other_id = other.id.to_string();

    app.post("/profile/delete")
        .acting_as(&user)
        .form([
            ("shown_email", EMAIL),
            ("password", PASSWORD),
            ("id", &other_id),
            ("user_id", &other_id),
        ])
        .await
        .assert_redirect_to("/login");

    assert!(!exists(&user).await?);
    assert!(exists(&other).await?);
    assert_eq!(session_ids().await?, ["guest", "theirs"]);
    Ok(())
}

#[laravel::test]
async fn story_0_3_a_failed_delete_changes_nothing(app: Application) -> laravel::Result<()> {
    let user = user_with_password(EMAIL).await?;
    add_session("mine", Some(&user)).await?;
    db::query!("CREATE TABLE holds_on (user_id bigint REFERENCES users (id))")
        .statement()
        .await?;
    db::table("holds_on").insert(values! { user_id: user.id }).await?;
    let login = log_in(&app, EMAIL, PASSWORD).await;

    app.post("/profile/delete")
        .with_cookies_from(&login)
        .form([("shown_email", EMAIL), ("password", PASSWORD)])
        .await
        .assert_status(500);

    assert!(exists(&user).await?);
    assert_eq!(session_ids().await?, ["mine"]);
    app.get("/shelf").with_cookies_from(&login).await.assert_ok();
    Ok(())
}

/// Reset links wait in the cache for an hour, filed under the account.
#[laravel::test]
async fn story_0_3_deletes_the_reset_link() {
    let app = app::testing::configure()
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.post("/send-reset-link", async |passwords: Passwords<User>| {
                    passwords.send_reset_link_with(EMAIL, async |_, _| Ok(())).await
                });
            });
        })
        .create();
    app.scope(async || {
        let user = user_with_password(EMAIL).await.unwrap();
        let link = format!("password_reset:web:{}", user.id);
        app.post("/send-reset-link").await.assert_ok();
        assert!(cache::has(&link).await.unwrap());

        app.post("/profile/delete")
            .acting_as(&user)
            .form([("shown_email", EMAIL), ("password", PASSWORD)])
            .await
            .assert_redirect_to("/login");
        assert!(!cache::has(&link).await.unwrap());
    })
    .await;
}

/// One tab shows Sam's delete page. In another, the browser logs in as Alex.
#[laravel::test]
async fn sec_delete_regression_only_the_account_shown(app: Application) -> laravel::Result<()> {
    let sam = google_only_user().await?;
    let alex = create!(User::factory() {
        email: "alex@gmail.com",
        google_id: "google-456",
        password: None::<PasswordHash>
    })
    .await?;
    let _google = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-456").verified_email("alex@gmail.com"),
    );
    let as_alex = app.get("/auth/google/callback").await;

    for form in [vec![("shown_email", EMAIL)], vec![]] {
        app.post("/profile/delete")
            .with_cookies_from(&as_alex)
            .form(form)
            .await
            .assert_redirect_to("/profile/delete")
            .assert_session_has(
                "status",
                "You're logged in to a different account now, so nothing was changed. Check that this is the right one.",
            );
    }
    assert!(exists(&sam).await? && exists(&alex).await?);

    app.post("/profile/delete")
        .with_cookies_from(&as_alex)
        .form([("shown_email", "alex@gmail.com")])
        .await
        .assert_redirect_to("/login");
    assert!(exists(&sam).await? && !exists(&alex).await?);
    Ok(())
}

/// Without an admin, nobody could approve bourbons, and only the console can make a new one.
#[laravel::test]
async fn story_0_3_the_only_admin_cannot_delete_their_account(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() { email: EMAIL, password: PASSWORD, role: Role::Admin }).await?;
    user_with_password("other@example.test").await?;
    let delete = async || {
        app.post("/profile/delete")
            .acting_as(&admin)
            .form([("shown_email", EMAIL), ("password", PASSWORD)])
            .await
    };

    app.get("/profile/delete")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("only_admin", true);
    delete()
        .await
        .assert_redirect_to("/profile/delete")
        .assert_session_has("status", ONLY_ADMIN);
    assert!(exists(&admin).await?);

    create!(User::factory() { role: Role::Admin }).await?;
    app.get("/profile/delete")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("only_admin", false);
    delete().await.assert_redirect_to("/login");
    assert!(!exists(&admin).await?);
    Ok(())
}

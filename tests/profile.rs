use app::models::{Role, User};
use laravel::auth::Passwords;
use laravel::auth::social::{self, Provider};
use laravel::cache;
use laravel::db::{self, values};
use laravel::hash::PasswordHash;
use laravel::http::client;
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

const EMAIL: &str = "sam@gmail.com";
const PASSWORD: &str = "copper kettle on the porch";
const DELETED: &str = "Your account is deleted.";
const TOO_MANY: &str = "Too many tries. Wait a few minutes and try again.";

async fn user_with_password(email: &str) -> laravel::Result<User> {
    create!(User::factory() { name: "Sam Porter", email: email, password: PASSWORD }).await
}

async fn google_only_user() -> laravel::Result<User> {
    create!(User::factory() { email: EMAIL, google_id: "google-123", password: None::<PasswordHash> }).await
}

fn google() -> social::SocialFake {
    social::fake().with(Provider::GOOGLE, social::User::fake("google-123").verified_email(EMAIL))
}

async fn log_in(app: &Application, email: &str) -> TestResponse {
    let form = [("email", email), ("password", PASSWORD), ("remember", "true")];
    app.post("/login").form(form).await
}

async fn exists(user: &User) -> laravel::Result<bool> {
    Ok(User::find(user.id).await?.is_some())
}

#[laravel::test]
async fn story_0_3_profile_shows_name_email_and_logins(app: Application) -> laravel::Result<()> {
    let password_only = user_with_password(EMAIL).await?;
    let both = create!(User::factory() { google_id: "google-456" }).await?;
    let google_only = create!(User::factory() { google_id: "google-789", password: None::<PasswordHash> }).await?;

    for (user, password, google) in [
        (password_only, true, false),
        (both, true, true),
        (google_only, false, true),
    ] {
        let page = app.get("/profile").acting_as(&user).await;
        assert_eq!(page.header("cache-control"), Some("no-store"));
        page.assert_dont_see("1985-06-15")
            .assert_dont_see("date_of_birth")
            .assert_dont_see("google-")
            .assert_inertia()
            .component("Profile/Show")
            .equals("auth.user", json!({ "name": user.name, "email": user.email }))
            .equals("logs_in_with", json!({ "password": password, "google": google }));
    }
    Ok(())
}

#[laravel::test]
async fn story_0_3_rename(app: Application) -> laravel::Result<()> {
    let user = user_with_password(EMAIL).await?;
    let other = user_with_password("other@example.test").await?;

    let saved = app
        .put("/profile")
        .from("/profile")
        .acting_as(&user)
        .form([("name", "Samantha Porter")])
        .await;
    saved
        .assert_redirect_to("/profile")
        .assert_session_has("status", "Your name is saved.");

    assert_eq!(User::find_or_fail(user.id).await?.name, "Samantha Porter");
    assert_eq!(User::find_or_fail(other.id).await?.name, "Sam Porter");
    Ok(())
}

#[laravel::test]
async fn story_0_3_rename_follows_the_sign_up_rules(app: Application) -> laravel::Result<()> {
    let user = user_with_password(EMAIL).await?;
    let rename = async |name: String| app.put("/profile").acting_as(&user).form([("name", name)]).await;

    for (name, message) in [
        (String::new(), "Enter your name."),
        ("   ".to_owned(), "Enter your name."),
        ("a".repeat(256), "255 characters"),
        ("S\0m".to_owned(), "Use only letters, numbers and symbols"),
    ] {
        rename(name).await.assert_invalid_messages(&[("name", message)]);
    }
    assert_eq!(User::find_or_fail(user.id).await?.name, "Sam Porter");

    rename("a".repeat(255)).await.assert_redirect_to("/profile");
    Ok(())
}

#[laravel::test]
async fn sec_profile_only_the_name_can_change(app: Application) -> laravel::Result<()> {
    let user = user_with_password(EMAIL).await?;
    let other = user_with_password("other@example.test").await?;
    let other_id = other.id.to_string();

    app.put("/profile")
        .acting_as(&user)
        .form([
            ("name", "Renamed"),
            ("id", &other_id),
            ("user_id", &other_id),
            ("email", "new@example.test"),
            ("role", "admin"),
            ("google_id", "google-999"),
        ])
        .await
        .assert_redirect_to("/profile");

    let user = User::find_or_fail(user.id).await?;
    assert_eq!((user.name.as_str(), user.email.as_str()), ("Renamed", EMAIL));
    assert_eq!((user.role, user.google_id), (Role::User, None));
    assert_eq!(User::find_or_fail(other.id).await?.name, "Sam Porter");
    Ok(())
}

#[laravel::test]
async fn sec_profile_guests_are_sent_to_login(app: Application) -> laravel::Result<()> {
    let user = user_with_password(EMAIL).await?;

    app.get("/profile").await.assert_redirect_to("/login");
    app.get("/profile/delete").await.assert_redirect_to("/login");
    app.put("/profile")
        .form([("name", "Nobody")])
        .await
        .assert_redirect_to("/login");
    app.post("/profile/delete")
        .form([("password", PASSWORD)])
        .await
        .assert_redirect_to("/login");
    app.post("/profile/delete/google-login")
        .await
        .assert_redirect_to("/login");

    assert_eq!(User::find_or_fail(user.id).await?.name, "Sam Porter");
    Ok(())
}

#[laravel::test]
async fn sec_profile_cross_site_posts_rejected(app: Application) -> laravel::Result<()> {
    let user = user_with_password(EMAIL).await?;

    app.put("/profile")
        .header("sec-fetch-site", "cross-site")
        .acting_as(&user)
        .form([("name", "Changed")])
        .await
        .assert_status(403);
    app.post("/profile/delete")
        .header("sec-fetch-site", "cross-site")
        .acting_as(&user)
        .form([("password", PASSWORD)])
        .await
        .assert_status(403);

    assert_eq!(User::find_or_fail(user.id).await?.name, "Sam Porter");
    Ok(())
}

#[laravel::test]
async fn story_0_3_delete_with_password(app: Application) -> laravel::Result<()> {
    let _http = client::fake();
    let user = user_with_password(EMAIL).await?;
    let login = log_in(&app, EMAIL).await;

    let page = app.get("/profile/delete").with_cookies_from(&login).await;
    assert_eq!(page.header("cache-control"), Some("no-store"));
    page.assert_inertia()
        .component("Profile/Delete")
        .equals("proof", "password");

    let deleted = app
        .post("/profile/delete")
        .with_cookies_from(&login)
        .form([("password", PASSWORD)])
        .await;
    deleted.assert_redirect_to("/login").assert_guest();
    assert!(!exists(&user).await?);

    app.get("/login")
        .with_cookies_from(&deleted)
        .await
        .assert_see("\"clearHistory\":true")
        .assert_inertia()
        .equals("status", DELETED);
    log_in(&app, EMAIL).await.assert_invalid(&["email"]).assert_guest();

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
        .form([("password", "not the password")])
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
            .form([("password", password)])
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
        .form([("password", PASSWORD)])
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
    let phone = log_in(&app, EMAIL).await;
    let laptop = log_in(&app, EMAIL).await;
    app.get("/shelf").with_cookies_from(&phone).await.assert_ok();

    app.post("/profile/delete")
        .with_cookies_from(&laptop)
        .form([("password", PASSWORD)])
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
        .form([("password", PASSWORD), ("id", &other_id), ("user_id", &other_id)])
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
    let login = log_in(&app, EMAIL).await;

    app.post("/profile/delete")
        .with_cookies_from(&login)
        .form([("password", PASSWORD)])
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
            .form([("password", PASSWORD)])
            .await
            .assert_redirect_to("/login");
        assert!(!cache::has(&link).await.unwrap());
    })
    .await;
}

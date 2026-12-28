mod common;

use app::models::User;
use laravel::auth::ResetPasswordEmail;
use laravel::auth::social::{self, Provider};
use laravel::hash::PasswordHash;
use laravel::http::client;
use laravel::mail::{self, MailFake};
use laravel::model::create;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::task;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use sha1::{Digest, Sha1};

use common::{PASSWORD, log_in, user_with_password};

const EMAIL: &str = "sam@example.test";
const NEW_PASSWORD: &str = "seven oak staves by the river";
const ALREADY_LOGGED_IN: &str = "You're already logged in. To reset your password, log out first.";
const STILL_LOGGED_IN: &str =
    "You're logged in, so your password wasn't changed. To use a reset link, log out and open it again.";
const LINK_SENT: &str = "If that email has an account, we've sent it a link. It works for 1 hour. \
                         Check your spam folder if you don't see it.";

async fn ask(app: &Application, email: &str) -> TestResponse {
    app.post("/forgot-password")
        .from("/forgot-password")
        .form([("email", email)])
        .await
}

/// The email goes out after the answer, so this waits for it. Returns the link's path.
async fn emailed_link(mail: &MailFake, number: usize) -> String {
    for _ in 0..500 {
        if let Some(email) = mail.queued::<ResetPasswordEmail>().get(number - 1) {
            let url = &email.mailable().url;
            return url[url.find("/reset-password/").unwrap()..].to_owned();
        }
        task::sleep(10.milliseconds()).await;
    }
    panic!("reset email {number} never came");
}

async fn new_link(app: &Application, mail: &MailFake) -> String {
    let number = mail.queued::<ResetPasswordEmail>().len() + 1;
    ask(app, EMAIL).await.assert_redirect_to("/forgot-password");
    emailed_link(mail, number).await
}

async fn reset(app: &Application, link: &str, password: &str) -> TestResponse {
    app.post(link).form([("password", password)]).await
}

async fn assert_link_works(app: &Application, link: &str, works: bool) {
    let page = app.get(link).await;
    let page = page.assert_ok().assert_inertia();
    page.component("auth/ResetPassword");
    if works {
        page.equals("link.email", EMAIL);
    } else {
        page.equals("link", json!(null));
    }
}

async fn status_after(app: &Application, response: &TestResponse, page: &str, status: &str) {
    app.get(page)
        .with_cookies_from(response)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("status", status);
}

#[laravel::test]
async fn story_0_4_link_changes_the_password(app: Application) -> laravel::Result<()> {
    let (mail, _http) = (mail::fake(), client::fake());
    let user = user_with_password(EMAIL).await?;
    app.get("/forgot-password")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/ForgotPassword");

    // Capital letters don't matter.
    ask(&app, "Sam@Example.TEST")
        .await
        .assert_redirect_to("/forgot-password");
    let link = emailed_link(&mail, 1).await;
    mail.assert_queued_to::<ResetPasswordEmail>(&user);
    assert_link_works(&app, &link, true).await;

    let done = reset(&app, &link, NEW_PASSWORD).await;
    done.assert_redirect_to("/login").assert_guest();
    let status = "Your password is changed. Log in with the new one.";
    status_after(&app, &done, "/login", status).await;

    log_in(&app, EMAIL, PASSWORD).await.assert_invalid(&["email"]);
    log_in(&app, EMAIL, NEW_PASSWORD).await.assert_authenticated_as(&user);
    Ok(())
}

#[laravel::test]
async fn story_0_4_link_single_use(app: Application) -> laravel::Result<()> {
    let (mail, _http) = (mail::fake(), client::fake());
    user_with_password(EMAIL).await?;
    let link = new_link(&app, &mail).await;
    reset(&app, &link, NEW_PASSWORD).await.assert_redirect_to("/login");

    assert_link_works(&app, &link, false).await;
    reset(&app, &link, "another good long password")
        .await
        .assert_redirect_to(&link);
    log_in(&app, EMAIL, NEW_PASSWORD).await.assert_redirect_to("/shelf");
    Ok(())
}

#[laravel::test]
async fn story_0_4_link_used_twice_at_once(app: Application) -> laravel::Result<()> {
    let (mail, _http) = (mail::fake(), client::fake());
    user_with_password(EMAIL).await?;
    let link = new_link(&app, &mail).await;

    let (a, b, c) = task::join!(
        reset(&app, &link, "first good long password"),
        reset(&app, &link, "second good long password"),
        reset(&app, &link, "third good long password"),
    );

    let worked = |response: &TestResponse| response.header("location").is_some_and(|url| url.ends_with("/login"));
    assert_eq!([a, b, c].iter().filter(|response| worked(response)).count(), 1);
    Ok(())
}

#[laravel::test]
async fn story_0_4_link_expires_within_an_hour(app: Application) -> laravel::Result<()> {
    let (mail, _http) = (mail::fake(), client::fake());
    user_with_password(EMAIL).await?;
    let link = new_link(&app, &mail).await;

    app.travel(59.minutes());
    assert_link_works(&app, &link, true).await;
    app.travel(61.seconds());
    assert_link_works(&app, &link, false).await;
    reset(&app, &link, NEW_PASSWORD).await.assert_redirect_to(&link);
    log_in(&app, EMAIL, PASSWORD).await.assert_redirect_to("/shelf");
    Ok(())
}

#[laravel::test]
async fn story_0_4_newer_link_replaces_older(app: Application) -> laravel::Result<()> {
    let (mail, _http) = (mail::fake(), client::fake());
    user_with_password(EMAIL).await?;
    let older = new_link(&app, &mail).await;
    app.travel(61.seconds());
    let newer = new_link(&app, &mail).await;

    assert_link_works(&app, &older, false).await;
    reset(&app, &older, NEW_PASSWORD).await.assert_redirect_to(&older);
    assert_link_works(&app, &newer, true).await;
    reset(&app, &newer, NEW_PASSWORD).await.assert_redirect_to("/login");
    Ok(())
}

#[laravel::test]
async fn story_0_4_guests_only(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = user_with_password(EMAIL).await?;
    let link = new_link(&app, &mail).await;

    for (page, status) in [("/forgot-password", ALREADY_LOGGED_IN), (&link, STILL_LOGGED_IN)] {
        for visit in [app.get(page), app.post(page).form([("password", NEW_PASSWORD)])] {
            visit
                .acting_as(&user)
                .await
                .assert_redirect_to("/shelf")
                .assert_session_has("status", status);
        }
    }
    assert_link_works(&app, &link, true).await;
    Ok(())
}

/// Google-only accounts, and ones whose password was cleared when Google was linked, have none.
#[laravel::test]
async fn story_0_4_account_without_a_password_can_set_one(app: Application) -> laravel::Result<()> {
    let (mail, _http) = (mail::fake(), client::fake());
    let user =
        create!(User::factory() { email: EMAIL, google_id: "google-123", password: None::<PasswordHash> }).await?;

    let link = new_link(&app, &mail).await;
    reset(&app, &link, NEW_PASSWORD).await.assert_redirect_to("/login");

    log_in(&app, EMAIL, NEW_PASSWORD).await.assert_authenticated_as(&user);
    let google = social::User::fake("google-123").verified_email(EMAIL);
    let _google = social::fake().with(Provider::GOOGLE, google);
    app.get("/auth/google/callback").await.assert_authenticated_as(&user);
    Ok(())
}

#[laravel::test]
async fn story_0_4_email_is_plain(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    user_with_password(EMAIL).await?;
    let link = new_link(&app, &mail).await;

    let email = &mail.queued::<ResetPasswordEmail>()[0];
    assert_eq!(email.subject(), "Reset your password");
    let text = email.text().unwrap();
    for words in [
        "your Bourbon Rack account",
        "60 minutes",
        "Ignore this email if it wasn't you.",
        link.as_str(),
    ] {
        assert!(text.contains(words), "{words} missing from {text}");
    }
    Ok(())
}

#[laravel::test]
async fn story_0_4_email_typos_get_a_plain_message(app: Application) {
    let mail = mail::fake();
    let too_long = format!("{}@example.test", "a".repeat(250));

    for (email, message) in [
        ("", "Enter your email."),
        ("sam", "Enter a full email address, like sam@example.com."),
        (&too_long, "email"),
    ] {
        ask(&app, email)
            .await
            .assert_redirect_to("/forgot-password")
            .assert_invalid_messages(&[("email", message)]);
    }
    mail.assert_nothing_sent();
}

/// The page sends no referrer, so "back" alone would land on whatever was opened last.
#[laravel::test]
async fn story_0_4_mistakes_return_to_the_link(app: Application) -> laravel::Result<()> {
    let (mail, _http) = (mail::fake(), client::fake());
    user_with_password(EMAIL).await?;
    let link = new_link(&app, &mail).await;
    let other_tab = app.get("/register").await;

    let submit = async |password: &'static str| {
        app.post(&link)
            .with_cookies_from(&other_tab)
            .header("x-inertia", "true")
            .form([("password", password)])
            .await
    };
    submit("too short")
        .await
        .assert_redirect_to(&link)
        .assert_invalid(&["password"]);

    // A full page load, so the login page doesn't inherit the no-referrer rule.
    let done = submit(NEW_PASSWORD).await;
    done.assert_status(409);
    assert!(done.header("x-inertia-location").unwrap().ends_with("/login"));
    Ok(())
}

#[laravel::test]
async fn sec_reset_same_response(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    user_with_password(EMAIL).await?;

    // The unknown email goes first, so an email to it would have arrived by the end.
    for email in ["nobody@example.test", EMAIL] {
        let answer = ask(&app, email).await;
        answer.assert_status(302).assert_redirect_to("/forgot-password");
        status_after(&app, &answer, "/forgot-password", LINK_SENT).await;
    }

    emailed_link(&mail, 1).await;
    mail.assert_queued_times::<ResetPasswordEmail>(1);
    mail.assert_queued_to::<ResetPasswordEmail>(EMAIL);
    Ok(())
}

/// Nothing about the account is looked up before the answer, so its timing can't differ.
#[laravel::test]
async fn sec_reset_answer_does_not_wait_for_the_account(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();
    laravel::db::query!("ALTER TABLE users RENAME TO users_elsewhere")
        .statement()
        .await?;

    let answer = ask(&app, EMAIL).await;
    answer.assert_redirect_to("/forgot-password");
    status_after(&app, &answer, "/forgot-password", LINK_SENT).await;
    Ok(())
}

#[laravel::test]
async fn sec_reset_password_rules_match_sign_up(app: Application) -> laravel::Result<()> {
    let hash = Sha1::digest("password on every list")
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect::<String>();
    let list = format!("{}:42\r\n", &hash[5..]);
    let _http = client::fake().with("api.pwnedpasswords.com/range/*", list);
    let mail = mail::fake();
    user_with_password(EMAIL).await?;
    let link = new_link(&app, &mail).await;

    for (password, message) in [
        ("", "Enter a password."),
        ("elevenchars", "at least 12 characters"),
        (&"a".repeat(65), "64 characters"),
        ("password on every list", "This password has appeared in a data breach"),
    ] {
        reset(&app, &link, password)
            .await
            .assert_redirect_to(&link)
            .assert_invalid_messages(&[("password", message)]);
    }

    // None of those used up the link.
    reset(&app, &link, "twelveletter").await.assert_redirect_to("/login");
    app.travel(61.seconds());
    let link = new_link(&app, &mail).await;
    reset(&app, &link, &"a".repeat(64)).await.assert_redirect_to("/login");
    Ok(())
}

#[laravel::test]
async fn sec_reset_made_up_links_do_nothing(app: Application) -> laravel::Result<()> {
    let (mail, http) = (mail::fake(), client::fake());
    user_with_password(EMAIL).await?;
    create!(User::factory() { email: "other@example.test" }).await?;
    let real = new_link(&app, &mail).await;
    let (token, _) = real.split_once('?').unwrap();

    for link in [
        "/reset-password/made-up?email=sam%40example.test".to_owned(),
        // A real token, for someone else or for nobody.
        format!("{token}?email=other%40example.test"),
        format!("{token}?email=nobody%40example.test"),
        token.to_owned(),
    ] {
        assert_link_works(&app, &link, false).await;
        app.post(&link)
            .form([("password", NEW_PASSWORD)])
            .await
            .assert_redirect_contains("/reset-password/")
            .assert_guest();
    }
    http.assert_sent_count(0);
    log_in(&app, EMAIL, PASSWORD).await.assert_redirect_to("/shelf");
    Ok(())
}

#[laravel::test]
async fn sec_reset_ends_every_session(app: Application) -> laravel::Result<()> {
    let (mail, _http) = (mail::fake(), client::fake());
    user_with_password(EMAIL).await?;
    let elsewhere = log_in(&app, EMAIL, PASSWORD).await;
    app.get("/shelf").with_cookies_from(&elsewhere).await.assert_ok();

    let link = new_link(&app, &mail).await;
    reset(&app, &link, NEW_PASSWORD).await.assert_redirect_to("/login");

    app.get("/shelf")
        .with_cookies_from(&elsewhere)
        .await
        .assert_redirect_to("/login");
    // Past the session's lifetime, only "Keep me logged in" is left to try.
    app.travel(5.hours());
    app.get("/shelf")
        .with_cookies_from(&elsewhere)
        .await
        .assert_redirect_to("/login");
    Ok(())
}

#[laravel::test]
async fn sec_reset_verifies_the_email(app: Application) -> laravel::Result<()> {
    let (mail, _http) = (mail::fake(), client::fake());
    create!(User::factory().unverified() { email: EMAIL }).await?;
    let link = new_link(&app, &mail).await;
    assert!(User::query().first_or_fail().await?.email_verified_at.is_none());

    reset(&app, &link, NEW_PASSWORD).await.assert_redirect_to("/login");
    assert!(User::query().first_or_fail().await?.email_verified_at.is_some());
    Ok(())
}

#[laravel::test]
async fn sec_reset_keeps_the_first_verified_date(app: Application) -> laravel::Result<()> {
    let (mail, _http) = (mail::fake(), client::fake());
    let first: Timestamp = "2026-01-02T03:04:05Z".parse().unwrap();
    create!(User::factory() { email: EMAIL, email_verified_at: first }).await?;
    let link = new_link(&app, &mail).await;

    reset(&app, &link, NEW_PASSWORD).await.assert_redirect_to("/login");
    assert_eq!(User::query().first_or_fail().await?.email_verified_at, Some(first));
    Ok(())
}

#[laravel::test]
async fn sec_reset_clears_login_limits(app: Application) -> laravel::Result<()> {
    let (mail, _http) = (mail::fake(), client::fake());
    user_with_password(EMAIL).await?;
    let link = new_link(&app, &mail).await;
    let tries_left = async || {
        let key = format!("login-account:{EMAIL}");
        let quota = rate_limit::check(&key, Limit::per_hour(100)).await.unwrap();
        quota.unwrap().remaining()
    };
    for _ in 0..5 {
        log_in(&app, EMAIL, "not the password").await.assert_invalid(&["email"]);
    }
    log_in(&app, EMAIL, PASSWORD)
        .await
        .assert_invalid_messages(&[("email", "Too many tries")]);
    assert!(tries_left().await < 99);

    reset(&app, &link, NEW_PASSWORD).await.assert_redirect_to("/login");
    assert!(tries_left().await >= 99);
    log_in(&app, EMAIL, NEW_PASSWORD).await.assert_redirect_to("/shelf");
    Ok(())
}

/// The limit counts emails without an account too, so reaching it reveals nothing.
#[laravel::test]
async fn sec_reset_throttled_per_email(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();
    user_with_password(EMAIL).await?;
    let ask_from = async |address: u8, email: &str| {
        app.post("/forgot-password")
            .with_ip([203, 0, 113, address])
            .form([("email", email)])
            .await
    };
    app.freeze_time();

    for email in ["nobody@example.test", EMAIL] {
        for address in 0..5 {
            ask_from(address, email).await.assert_valid(&["email"]);
        }
        let message = "Too many tries for this email. Try again in 12 minutes.";
        ask_from(5, email).await.assert_invalid_messages(&[("email", message)]);
    }

    app.travel(11.minutes());
    ask_from(5, EMAIL)
        .await
        .assert_invalid_messages(&[("email", "Try again in 1 minute.")]);
    app.travel(1.minute());
    ask_from(5, EMAIL).await.assert_valid(&["email"]);
    Ok(())
}

#[laravel::test]
async fn sec_reset_throttled_per_address(app: Application) {
    let _mail = mail::fake();
    app.freeze_time();
    for number in 0..20 {
        ask(&app, &format!("person{number}@example.test"))
            .await
            .assert_redirect();
    }
    ask(&app, "person20@example.test").await.assert_status(429);

    for _ in 0..30 {
        app.get("/reset-password/made-up").await.assert_ok();
    }
    app.post("/reset-password/made-up").await.assert_status(429);
}

/// The page's address is the secret: no copy in the browser's cache, and no other page or site hears of it.
#[laravel::test]
async fn sec_reset_link_does_not_leak(app: Application) -> laravel::Result<()> {
    let (mail, _http) = (mail::fake(), client::fake());
    user_with_password(EMAIL).await?;
    let link = new_link(&app, &mail).await;

    let mut responses = vec![
        app.get(&link).await,
        app.get("/reset-password/made-up").await,
        reset(&app, &link, "too short").await,
        reset(&app, &link, NEW_PASSWORD).await,
    ];
    for _ in 0..30 {
        responses.push(app.get("/reset-password/made-up").await);
    }
    responses.last().unwrap().assert_status(429);
    for response in responses {
        assert_eq!(response.header("cache-control"), Some("no-store"));
        assert_eq!(response.header("referrer-policy"), Some("no-referrer"));
    }
    Ok(())
}

/// Postgres refuses a NUL character, so without a check this would be a server error.
#[laravel::test]
async fn story_0_4_regression_nul_in_a_link_is_a_dead_link(app: Application) {
    let link = "/reset-password/made-up?email=a%00b";

    assert_link_works(&app, link, false).await;
    reset(&app, link, NEW_PASSWORD)
        .await
        .assert_redirect_contains("/reset-password/");
}

#[laravel::test]
async fn sec_reset_ends_phone_logins(app: Application) -> laravel::Result<()> {
    let (mail, _http) = (mail::fake(), client::fake());
    user_with_password(EMAIL).await?;
    let phone_login = async |password: &str| {
        app.post("/api/login")
            .json(json!({ "email": EMAIL, "password": password }))
            .await
    };
    let old = phone_login(PASSWORD).await.json()["token"].as_str().unwrap().to_owned();
    app.get("/api/me/export").token(&old).await.assert_ok();

    reset(&app, &new_link(&app, &mail).await, NEW_PASSWORD)
        .await
        .assert_redirect_to("/login");

    app.get("/api/me/export").token(&old).await.assert_unauthorized();
    phone_login(PASSWORD).await.assert_unprocessable();
    phone_login(NEW_PASSWORD).await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn sec_hosted_copies_make_everyone_wait_for_the_reset_email() {
    let app = app::testing::configure()
        .with_env("RESET_EMAIL_WAIT_MS", "400")
        .create();

    let started = std::time::Instant::now();
    ask(&app, "nobody@example.test")
        .await
        .assert_redirect_to("/forgot-password");

    assert!(started.elapsed().as_millis() >= 400);
}

#[laravel::test]
async fn story_0_4_a_live_site_without_email_promises_none() {
    for (mailer, can_email) in [("log", false), ("resend", true)] {
        // Not `testing::configure()`: this is about how the live site behaves.
        let app = app::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_envs([
                ("APP_ENV", "production"),
                ("CACHE_STORE", "memory"),
                ("SESSION_DRIVER", "memory"),
                ("MAIL_MAILER", mailer),
                ("RESEND_API_KEY", "re_test"),
            ])
            .create();

        app.get("/forgot-password")
            .await
            .assert_inertia()
            .equals("can_email", can_email);
        if !can_email {
            ask(&app, "sam@example.test")
                .await
                .assert_redirect_to("/forgot-password")
                .assert_session_missing("status");
        }
    }
}

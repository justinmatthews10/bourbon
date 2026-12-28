mod common;

use app::models::{ApiToken, ShelfState, User};
use laravel::hash::PasswordHash;
use laravel::http::client;
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::json;

use common::{PASSWORD, log_in, person_and_bourbon, put_on_shelf, user_with_password};

const EMAIL: &str = "sam@example.test";
const NO_MATCH: &str = "That email and password don't match an account.";

async fn phone_login(app: &Application, email: &str, password: &str) -> TestResponse {
    app.post("/api/login")
        .json(json!({ "email": email, "password": password }))
        .await
}

async fn token(app: &Application) -> String {
    let login = phone_login(app, EMAIL, PASSWORD).await;
    login.assert_ok();
    login.json()["token"].as_str().unwrap().to_owned()
}

async fn export(app: &Application, token: &str) -> TestResponse {
    app.get("/api/me/export").token(token).await
}

async fn assert_refused(app: &Application, token: &str) {
    let refused = export(app, token).await;
    refused.assert_unauthorized();
    assert_eq!(refused.header("www-authenticate"), Some("Bearer"));
    assert!(!refused.text().contains("bourbons"));
}

#[laravel::test]
async fn story_6_1_phone_app_logs_in_and_exports(app: Application) -> laravel::Result<()> {
    let person = user_with_password(EMAIL).await?;
    let (other, product) = person_and_bourbon().await?;
    put_on_shelf(&person, &product, Some(ShelfState::Wishlist)).await?;
    put_on_shelf(&other, &product, Some(ShelfState::Tasted)).await?;

    let response = export(&app, &token(&app).await).await;

    response.assert_ok();
    assert_eq!(response.header("cache-control"), Some("no-store"));
    let body = response.json();
    assert_eq!(
        (&body["version"], &body["bourbons"][0]["shelf"]),
        (&json!(1), &json!("wishlist"))
    );
    assert_eq!(body["bourbons"].as_array().map(Vec::len), Some(1));
    Ok(())
}

#[laravel::test]
async fn sec_token_is_kept_only_as_a_hash(app: Application) -> laravel::Result<()> {
    user_with_password(EMAIL).await?;
    let token = token(&app).await;

    let kept = ApiToken::query().first_or_fail().await?;

    assert!(token.len() >= 40);
    assert_ne!(kept.token_hash, token);
    assert_eq!(kept.token_hash.len(), 64);
    assert_refused(&app, &kept.token_hash).await;
    Ok(())
}

#[laravel::test]
async fn sec_no_export_without_a_working_token(app: Application) -> laravel::Result<()> {
    user_with_password(EMAIL).await?;
    app.get("/api/me/export").await.assert_unauthorized();
    assert_refused(&app, "").await;
    assert_refused(&app, "made-up").await;

    // Being logged in on the website isn't enough: another site could send those cookies along.
    let login = log_in(&app, EMAIL, PASSWORD).await;
    app.get("/api/me/export")
        .with_cookies_from(&login)
        .await
        .assert_unauthorized();
    Ok(())
}

#[laravel::test]
async fn sec_token_ends_after_90_days(app: Application) -> laravel::Result<()> {
    user_with_password(EMAIL).await?;
    app.freeze_second();
    let token = token(&app).await;

    app.travel((90 * 24 * 60 - 1).minutes());
    export(&app, &token).await.assert_ok();
    app.travel(1.minutes());
    assert_refused(&app, &token).await;
    Ok(())
}

#[laravel::test]
async fn sec_phone_logout_ends_only_that_phone(app: Application) -> laravel::Result<()> {
    user_with_password(EMAIL).await?;
    let (lost, kept) = (token(&app).await, token(&app).await);

    app.delete("/api/login").token(&lost).await.assert_no_content();

    assert_refused(&app, &lost).await;
    export(&app, &kept).await.assert_ok();
    app.delete("/api/login").await.assert_unauthorized();
    Ok(())
}

#[laravel::test]
async fn sec_removing_the_password_ends_phone_logins(app: Application) -> laravel::Result<()> {
    let mut person = create!(User::factory() { email: EMAIL, password: PASSWORD, email_verified_at: None }).await?;
    let token = token(&app).await;

    assert!(person.link_google("google-123".to_owned()).await?);

    assert_refused(&app, &token).await;
    Ok(())
}

#[laravel::test]
async fn sec_deleted_account_has_no_phone_logins(app: Application) -> laravel::Result<()> {
    let _http = client::fake();
    user_with_password(EMAIL).await?;
    let token = token(&app).await;
    let login = log_in(&app, EMAIL, PASSWORD).await;

    app.post("/profile/delete")
        .with_cookies_from(&login)
        .form([("shown_email", EMAIL), ("password", PASSWORD)])
        .await
        .assert_redirect_to("/login");

    assert_refused(&app, &token).await;
    assert_eq!(ApiToken::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn sec_phone_login_tells_nobody_who_has_an_account(app: Application) -> laravel::Result<()> {
    user_with_password(EMAIL).await?;
    create!(User::factory() { email: "google@example.test", google_id: "g-1", password: None::<PasswordHash> }).await?;

    for (email, password) in [
        (EMAIL, "wrong password"),
        ("nobody@example.test", PASSWORD),
        ("google@example.test", PASSWORD),
    ] {
        let refused = phone_login(&app, email, password).await;
        refused.assert_unprocessable();
        assert_eq!(refused.json()["errors"], json!({ "email": [NO_MATCH] }), "{email}");
    }
    assert_eq!(ApiToken::query().count().await?, 0);
    Ok(())
}

/// Otherwise someone could guess twice as often by using both.
#[laravel::test]
async fn sec_phone_and_web_logins_share_their_limits(app: Application) -> laravel::Result<()> {
    user_with_password(EMAIL).await?;
    for _ in 0..3 {
        phone_login(&app, EMAIL, "wrong password").await.assert_unprocessable();
    }
    for _ in 0..2 {
        log_in(&app, EMAIL, "wrong password").await.assert_invalid(&["email"]);
    }

    let blocked = phone_login(&app, EMAIL, PASSWORD).await;

    blocked.assert_unprocessable();
    assert!(blocked.text().contains("Too many tries"));
    log_in(&app, EMAIL, PASSWORD).await.assert_invalid(&["email"]);
    Ok(())
}

#[laravel::test]
async fn sec_only_the_newest_phone_logins_are_kept(app: Application) -> laravel::Result<()> {
    user_with_password(EMAIL).await?;
    let first = token(&app).await;
    let second = token(&app).await;
    for _ in 0..19 {
        app.travel(3.seconds());
        token(&app).await;
    }

    assert_eq!(ApiToken::query().count().await?, 20);
    assert_refused(&app, &first).await;
    export(&app, &second).await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn story_6_1_profile_logs_out_all_phones(app: Application) -> laravel::Result<()> {
    let person = user_with_password(EMAIL).await?;
    let other = user_with_password("other@example.test").await?;
    let others = phone_login(&app, "other@example.test", PASSWORD).await.json()["token"]
        .as_str()
        .unwrap()
        .to_owned();
    let tokens = [token(&app).await, token(&app).await];
    let shown = async |person: &User, count: u64| {
        let page = app.get("/profile").acting_as(person).await;
        page.assert_inertia().equals("phone_logins", count);
    };
    shown(&person, 2).await;

    // A page left open while someone else logged in changes nothing.
    let end_all = async |email: &'static str| {
        app.delete("/profile/phone-logins")
            .acting_as(&person)
            .form([("shown_email", email)])
            .await
            .assert_redirect_to("/profile");
    };
    end_all("other@example.test").await;
    shown(&person, 2).await;

    end_all(EMAIL).await;

    shown(&person, 0).await;
    for token in &tokens {
        assert_refused(&app, token).await;
    }
    shown(&other, 1).await;
    export(&app, &others).await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn sec_no_website_can_use_the_phone_login(app: Application) -> laravel::Result<()> {
    user_with_password(EMAIL).await?;
    let from_a_website = async |password: &str| {
        app.post("/api/login")
            .header("origin", "https://elsewhere.example")
            .form([("email", EMAIL), ("password", password)])
            .await
    };

    let refused = from_a_website(PASSWORD).await;
    refused.assert_forbidden();
    assert_eq!(refused.header("access-control-allow-origin"), None);
    assert_eq!(ApiToken::query().count().await?, 0);

    // Far more than anyone's limit, and their own login still works.
    for _ in 0..40 {
        from_a_website("a wrong guess").await.assert_forbidden();
    }
    phone_login(&app, EMAIL, PASSWORD).await.assert_ok();
    Ok(())
}

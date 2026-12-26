mod common;

use app::models::{Role, User};
use laravel::hash::PasswordHash;
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::prelude::*;

use common::{PASSWORD, user_with_password};

const EMAIL: &str = "sam@gmail.com";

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
            .equals(
                "auth.user",
                json!({ "id": user.id, "name": user.name, "email": user.email }),
            )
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
        .form([("shown_email", EMAIL), ("name", "Samantha Porter")])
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
    let rename = async |name: String| {
        app.put("/profile")
            .acting_as(&user)
            .form([("shown_email", EMAIL), ("name", &name)])
            .await
    };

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
            ("shown_email", EMAIL),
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
        .form([("shown_email", EMAIL), ("name", "Nobody")])
        .await
        .assert_redirect_to("/login");
    app.post("/profile/delete")
        .form([("shown_email", EMAIL), ("password", PASSWORD)])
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
        .form([("shown_email", EMAIL), ("name", "Changed")])
        .await
        .assert_status(403);
    app.post("/profile/delete")
        .header("sec-fetch-site", "cross-site")
        .acting_as(&user)
        .form([("shown_email", EMAIL), ("password", PASSWORD)])
        .await
        .assert_status(403);

    assert_eq!(User::find_or_fail(user.id).await?.name, "Sam Porter");
    Ok(())
}

/// One tab shows Sam's profile. In another, the browser logs in as someone else.
#[laravel::test]
async fn sec_profile_regression_only_the_account_shown(app: Application) -> laravel::Result<()> {
    let other = user_with_password("other@example.test").await?;

    for form in [
        vec![("name", "Renamed"), ("shown_email", EMAIL)],
        vec![("name", "Renamed")],
    ] {
        app.put("/profile")
            .acting_as(&other)
            .form(form)
            .await
            .assert_redirect_to("/profile")
            .assert_session_has(
                "status",
                "You're logged in to a different account now, so nothing was changed. Check that this is the right one.",
            );
    }
    assert_eq!(User::find_or_fail(other.id).await?.name, "Sam Porter");
    Ok(())
}

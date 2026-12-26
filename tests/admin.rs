mod common;

use app::models::{Role, User};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::testing::TestRequest;
use laravel::testing::prelude::*;
use serde_json::Value;

use common::log_in;

const EMAIL: &str = "sam@example.test";

async fn person(email: &str, role: Role) -> laravel::Result<User> {
    create!(User::factory() { email: email, role: role }).await
}

async fn role_of(email: &str) -> laravel::Result<Role> {
    Ok(User::query().filter(User::email.eq(email)).first_or_fail().await?.role)
}

/// Every registered route under /admin, so a later one added outside the group is caught.
async fn admin_routes(app: &Application) -> laravel::Result<Vec<(String, String)>> {
    let listed = app.command("route:list --json").await;
    let routes: Vec<Value> = serde_json::from_str(listed.output())?;

    Ok(routes
        .iter()
        .flat_map(|route| {
            let uri = route["uri"].as_str().unwrap_or_default();
            let methods = route["methods"].as_array().cloned().unwrap_or_default();
            let is_admin = uri == "/admin" || uri.starts_with("/admin/");

            methods
                .into_iter()
                .filter_map(|method| method.as_str().map(str::to_owned))
                .filter(move |method| is_admin && method != "HEAD")
                .map(move |method| (method, uri.to_owned()))
        })
        .collect())
}

fn send(app: &Application, method: &str, path: &str) -> TestRequest {
    match method {
        "GET" => app.get(path),
        "POST" => app.post(path),
        "PUT" => app.put(path),
        "PATCH" => app.patch(path),
        _ => app.delete(path),
    }
}

/// `{product}` and friends become 1: access is refused before anything is looked up.
fn concrete(uri: &str) -> String {
    uri.split('/')
        .map(|part| if part.starts_with('{') { "1" } else { part })
        .collect::<Vec<_>>()
        .join("/")
}

#[laravel::test]
async fn story_a_0_command_promotes(app: Application) -> laravel::Result<()> {
    person(EMAIL, Role::User).await?;
    person("other@example.test", Role::User).await?;

    app.command_args(["user:promote-admin", "  Sam@Example.TEST "])
        .await
        .assert_successful()
        .assert_error_output_contains("sam@example.test is now an admin.");

    assert_eq!(role_of(EMAIL).await?, Role::Admin);
    assert_eq!(role_of("other@example.test").await?, Role::User);
    Ok(())
}

#[laravel::test]
async fn story_a_0_command_says_already_admin(app: Application) -> laravel::Result<()> {
    person(EMAIL, Role::Admin).await?;

    app.command("user:promote-admin sam@example.test")
        .await
        .assert_successful()
        .assert_error_output_contains("sam@example.test is already an admin.")
        .assert_error_output_missing("is now");

    assert_eq!(role_of(EMAIL).await?, Role::Admin);
    Ok(())
}

/// Anyone can sign up with the owner's email before they do.
#[laravel::test]
async fn sec_command_refuses_an_unconfirmed_email(app: Application) -> laravel::Result<()> {
    create!(User::factory().unverified() { email: EMAIL }).await?;

    app.command("user:promote-admin sam@example.test")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("Nobody has confirmed that sam@example.test is theirs.");

    assert_eq!(role_of(EMAIL).await?, Role::User);
    Ok(())
}

#[laravel::test]
async fn story_a_0_command_fails_without_an_account(app: Application) -> laravel::Result<()> {
    person("other@example.test", Role::User).await?;

    app.command("user:promote-admin sam@example.test")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("No account uses sam@example.test.");

    assert_eq!(User::query().count().await?, 1);
    assert_eq!(role_of("other@example.test").await?, Role::User);
    Ok(())
}

#[laravel::test]
async fn story_a_0_non_admin_403(app: Application) -> laravel::Result<()> {
    person(EMAIL, Role::User).await?;
    let login = log_in(&app, EMAIL, "password").await;

    let routes = admin_routes(&app).await?;
    assert!(routes.contains(&("GET".to_owned(), "/admin".to_owned())), "{routes:?}");

    for (method, uri) in routes {
        let path = concrete(&uri);

        send(&app, &method, &path)
            .with_cookies_from(&login)
            .await
            .assert_forbidden();
        send(&app, &method, &path).await.assert_redirect_to("/login");
    }
    Ok(())
}

#[laravel::test]
async fn sec_admin_actions_from_another_site_are_refused(app: Application) -> laravel::Result<()> {
    person(EMAIL, Role::Admin).await?;
    let login = log_in(&app, EMAIL, "password").await;
    let routes = admin_routes(&app).await?;
    let actions: Vec<_> = routes.iter().filter(|(method, _)| method != "GET").collect();
    assert!(actions.len() >= 3, "{actions:?}");

    for (method, uri) in actions {
        send(&app, method, &concrete(uri))
            .with_cookies_from(&login)
            .header("sec-fetch-site", "cross-site")
            .await
            .assert_forbidden();
    }
    Ok(())
}

#[laravel::test]
async fn story_a_0_admin_sees_admin_page(app: Application) -> laravel::Result<()> {
    person(EMAIL, Role::Admin).await?;
    let login = log_in(&app, EMAIL, "password").await;

    let page = app.get("/admin").with_cookies_from(&login).await;

    page.assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_inertia()
        .component("Admin/Index")
        .equals("auth.admin", true)
        .missing("auth.user.role");
    Ok(())
}

#[laravel::test]
async fn story_a_0_only_admins_are_told_they_are_admin(app: Application) -> laravel::Result<()> {
    person(EMAIL, Role::User).await?;

    app.get("/").await.assert_inertia().equals("auth.admin", false);

    let login = log_in(&app, EMAIL, "password").await;
    app.get("/shelf")
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("auth.admin", false)
        .missing("auth.user.role");
    Ok(())
}

#[laravel::test]
async fn sec_demoted_admin_loses_access_at_once(app: Application) -> laravel::Result<()> {
    let mut user = person(EMAIL, Role::Admin).await?;
    let login = log_in(&app, EMAIL, "password").await;
    app.get("/admin").with_cookies_from(&login).await.assert_ok();

    update!(user { role: Role::User }).await?;

    app.get("/admin").with_cookies_from(&login).await.assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn sec_login_ignores_role(app: Application) -> laravel::Result<()> {
    person(EMAIL, Role::User).await?;

    let login = app
        .post("/login")
        .form([
            ("email", EMAIL),
            ("password", "password"),
            ("remember", "true"),
            ("role", "admin"),
        ])
        .await;
    login.assert_redirect_to("/shelf");
    app.post("/logout")
        .with_cookies_from(&login)
        .form([("role", "admin")])
        .await
        .assert_redirect_to("/");

    assert_eq!(role_of(EMAIL).await?, Role::User);
    Ok(())
}

#[laravel::test]
async fn story_a_0_seed_makes_only_admin_an_admin(app: Application) -> laravel::Result<()> {
    app.command("db:seed").await.assert_successful();

    assert_eq!(role_of("admin@example.test").await?, Role::Admin);
    assert_eq!(role_of("demo@example.test").await?, Role::User);
    assert_eq!(role_of("demo2@example.test").await?, Role::User);
    Ok(())
}

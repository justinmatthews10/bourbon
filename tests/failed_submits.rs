mod common;

use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};

use common::{PASSWORD, user_with_password};

const EMAIL: &str = "sam@example.test";

/// With debugging off, as in production. Otherwise a failure shows its details instead of the error page.
fn production_like() -> Application {
    app::testing::configure().with_env("APP_DEBUG", "false").create()
}

/// Sends a request the way the pages do.
async fn visit(app: &Application, request: TestRequest) -> TestResponse {
    let page = app.get("/no-such-page").await.assert_inertia();
    let version = page.page().version.clone();
    request
        .header("x-inertia", "true")
        .header("x-inertia-version", version)
        .await
}

/// `keep_form_on_failure` only empties failed submits. Everything else passes through unchanged.
#[laravel::test]
async fn story_0_1_regression_page_visit_still_returns_a_page(app: Application) {
    let page = visit(&app, app.get("/login")).await;
    page.assert_ok().assert_see("\"component\":\"auth/Login\"");
    assert_eq!(page.header("x-inertia"), Some("true"));
}

#[laravel::test]
async fn story_0_1_regression_good_and_bad_submits_still_redirect(app: Application) -> laravel::Result<()> {
    user_with_password(EMAIL).await?;
    let log_in = |password| {
        app.post("/login")
            .from("/login")
            .form([("email", EMAIL), ("password", password)])
    };

    visit(&app, log_in("not the password"))
        .await
        .assert_redirect_back_with_errors(&["email"]);
    visit(&app, log_in(PASSWORD)).await.assert_redirect_to("/shelf");
    Ok(())
}

#[laravel::test]
async fn story_0_1_regression_database_error_on_submit_has_no_page() -> laravel::Result<()> {
    let app = production_like();
    app.scope(async || {
        laravel::db::query!("ALTER TABLE users RENAME TO users_gone")
            .statement()
            .await?;

        let log_in = app.post("/login").form([("email", EMAIL), ("password", PASSWORD)]);
        let submit = visit(&app, log_in).await;
        submit.assert_status(500);
        assert_eq!(submit.header("x-inertia"), None);
        assert_eq!(submit.text(), "");
        Ok(())
    })
    .await
}

#[laravel::test]
async fn story_0_1_regression_failing_page_visit_keeps_its_error_page() -> laravel::Result<()> {
    let app = production_like();
    app.scope(async || {
        let user = user_with_password(EMAIL).await?;
        laravel::db::query!("ALTER TABLE products RENAME TO products_gone")
            .statement()
            .await?;

        let page = visit(&app, app.get("/catalog").acting_as(&user)).await;
        page.assert_status(500).assert_see("\"component\":\"Error\"");
        assert_eq!(page.header("x-inertia"), Some("true"));
        Ok(())
    })
    .await
}

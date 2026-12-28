use app::models::User;
use laravel::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn harness_welcome_page_renders(app: Application) {
    app.get("/").await.assert_ok();
}

#[laravel::test]
async fn story_6_2_coming_soon_needs_a_login(app: Application) -> laravel::Result<()> {
    app.get("/recommendations").await.assert_redirect_to("/login");

    let person = User::factory().create().await?;
    app.get("/recommendations")
        .acting_as(&person)
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_inertia()
        .component("Recommendations/Index");
    Ok(())
}

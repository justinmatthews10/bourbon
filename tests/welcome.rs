use laravel::testing::prelude::*;

#[laravel::test]
async fn harness_welcome_page_renders(app: Application) {
    app.get("/").await.assert_ok();
}

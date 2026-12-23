use laravel::testing::prelude::*;

#[laravel::test]
async fn harness_up_returns_200(app: Application) {
    app.get("/up").await.assert_ok();
}

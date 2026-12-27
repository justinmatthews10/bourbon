use app::models::{Availability, Product, Release, ReleaseKind, User};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn story_2_2_page_lists_batches_years_and_picks(app: Application) -> laravel::Result<()> {
    let product = Product::factory().approved().create().await?;
    let batch = create!(Release::factory() { product: &product, kind: ReleaseKind::Batch, label: "Batch 7" }).await?;
    let pick = create!(Release::factory() {
        product: &product,
        kind: ReleaseKind::Pick,
        label: "Corner Shop",
        proof: Decimal::from(121),
    })
    .await?;
    let year = create!(Release::factory() {
        product: &product,
        kind: ReleaseKind::Year,
        label: "2024",
        availability: Availability::Allocated,
    })
    .await?;
    let other = Product::factory().approved().create().await?;
    let user = User::factory().create().await?;

    app.get(format!("/catalog/{}", product.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals(
            "product.releases",
            json!([
                { "id": year.id, "kind": "year", "label": "2024", "proof": null, "availability": "allocated" },
                { "id": batch.id, "kind": "batch", "label": "Batch 7", "proof": null, "availability": null },
                { "id": pick.id, "kind": "pick", "label": "Corner Shop", "proof": "121", "availability": null },
            ]),
        );
    app.get(format!("/catalog/{}", other.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("product.releases", 0);
    Ok(())
}

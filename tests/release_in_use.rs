mod common;

use app::models::{Bottle, Product, Release, Tasting, User};
use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use common::{admin, review_form, stored, submit};

/// A bourbon with a release for a bottle, one for a tasting, and one nobody uses.
async fn bourbon() -> laravel::Result<(Product, Release, Release, Release)> {
    let person = User::factory().create().await?;
    let product = Product::factory().approved().create().await?;
    let owned = create!(Release::factory() { product: &product, label: "Batch 1" }).await?;
    let rated = create!(Release::factory() { product: &product, label: "Batch 2" }).await?;
    let unused = create!(Release::factory() { product: &product, label: "Batch 3" }).await?;
    create!(Bottle::factory() { user: &person, product: &product, release: &owned }).await?;
    create!(Tasting::factory() { user: &person, product: &product, release: &rated }).await?;
    Ok((product, owned, rated, unused))
}

fn field(release: &Release) -> Value {
    json!({ "id": release.id, "kind": release.kind, "label": release.label })
}

#[laravel::test]
async fn story_a_1_a_release_on_a_shelf_cannot_be_removed(app: Application) -> laravel::Result<()> {
    let (product, owned, rated, unused) = bourbon().await?;
    let admin = admin().await?;
    let path = format!("/admin/catalog/{}", product.id);
    let send = async |releases: Value| -> laravel::Result<_> {
        let form = review_form(&product, json!({ "releases": releases })).await?;
        Ok(submit(&app, &admin, "PUT", &path, &form).await)
    };
    let message = |label: &str| {
        format!(
            "Someone has “{label}” in their stash now, so it can't be removed. Open this page again to get it back."
        )
    };

    send(json!([field(&rated)]))
        .await?
        .assert_invalid_messages(&[("releases", message("Batch 1").as_str())]);
    send(json!([field(&owned), field(&unused)]))
        .await?
        .assert_invalid_messages(&[("releases", message("Batch 2").as_str())]);
    let after = stored(&product).await?;
    assert_eq!(
        (after.releases.len(), after.name),
        (3, product.name.clone()),
        "nothing is saved"
    );

    send(json!([field(&owned), field(&rated)]))
        .await?
        .assert_valid(&["releases"]);
    assert_eq!(stored(&product).await?.releases.len(), 2);
    Ok(())
}

#[laravel::test]
async fn story_a_1_the_page_says_which_releases_are_on_a_shelf(app: Application) -> laravel::Result<()> {
    let (product, ..) = bourbon().await?;

    app.get(format!("/admin/catalog/{}", product.id))
        .acting_as(&admin().await?)
        .await
        .assert_inertia()
        .equals("entry.releases.0.in_use", true)
        .equals("entry.releases.1.in_use", true)
        .equals("entry.releases.2.in_use", false);
    Ok(())
}

#[laravel::test]
async fn story_2_2_the_database_keeps_a_release_that_is_in_use(_app: Application) -> laravel::Result<()> {
    let (_, owned, rated, unused) = bourbon().await?;

    for used in [owned, rated] {
        // Inside its own transaction, because a refused statement ends the one it's in.
        let deleted = db::transaction(async |_| used.clone().delete().await).await;
        assert!(deleted.is_err_and(|error| error.to_string().contains("_release_id_product_id_foreign")));
    }
    unused.delete().await?;
    Ok(())
}

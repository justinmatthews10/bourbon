mod common;

use app::models::{Product, ProductStatus, User};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use common::{admin, review_form, stored, submit, suggested_by, version};

async fn draft() -> laravel::Result<Product> {
    Product::factory().create().await
}

async fn approve(app: &Application, product: &Product, mut changes: Value) -> laravel::Result<TestResponse> {
    changes["approve"] = json!("true");
    let form = review_form(product, changes).await?;
    Ok(submit(
        app,
        &admin().await?,
        "PUT",
        &format!("/admin/catalog/{}", product.id),
        &form,
    )
    .await)
}

async fn seen_by(person: &User) -> laravel::Result<Vec<u64>> {
    let products = Product::query()
        .filter(Product::visible_to(person))
        .order_by(Product::id)
        .get()
        .await?;
    Ok(products.into_iter().map(|product| product.id).collect())
}

#[laravel::test]
async fn story_a_1_approve_saves_the_edits_too(app: Application) -> laravel::Result<()> {
    let product = draft().await?;

    approve(&app, &product, json!({ "name": "Moth & Ember" }))
        .await?
        .assert_redirect_to("/admin/catalog")
        .assert_session_has("status", "“Moth & Ember” is approved. Everyone can see it now.");

    let saved = stored(&product).await?;
    assert_eq!(
        (saved.name.as_str(), saved.status),
        ("Moth & Ember", ProductStatus::Approved)
    );
    Ok(())
}

#[laravel::test]
async fn story_a_1_approve_needs_a_correct_label(app: Application) -> laravel::Result<()> {
    let bonded = json!(["bottled_in_bond"]);
    let release =
        |proof: &str| json!([{ "kind": "year", "label": "1" }, { "kind": "year", "label": "2", "proof": proof }]);
    let grains =
        |corn: &str| json!({ "corn_percent": corn, "rye_percent": "9", "wheat_percent": "0", "barley_percent": "9" });

    for (changes, field, message) in [
        (
            json!({ "availability": "" }),
            "availability",
            "Choose how hard it is to find.",
        ),
        (json!({ "styles": null }), "styles", "Choose at least one style."),
        (
            json!({ "proof": "79.99" }),
            "proof",
            "Bourbon is bottled at 80 proof or higher.",
        ),
        (
            json!({ "styles": bonded }),
            "proof",
            "Bottled-in-bond is exactly 100 proof.",
        ),
        (
            json!({ "styles": bonded, "proof": "100", "age_years": "3" }),
            "age_years",
            "Bottled-in-bond is at least 4 years old.",
        ),
        (
            json!({ "styles": ["straight_bourbon"], "age_years": "1" }),
            "age_years",
            "Straight bourbon is at least 2 years old.",
        ),
        (grains("50"), "corn_percent", "Bourbon is made from at least 51% corn."),
        (
            json!({ "releases": release("79") }),
            "releases.1.proof",
            "Bourbon is bottled at 80 proof or higher.",
        ),
        (
            json!({ "styles": bonded, "proof": "100", "releases": release("101") }),
            "releases.1.proof",
            "Bottled-in-bond is exactly 100 proof.",
        ),
    ] {
        let product = draft().await?;
        approve(&app, &product, changes)
            .await?
            .assert_redirect_back_with_errors(&[field])
            .assert_invalid_messages(&[(field, message)]);
        let saved = stored(&product).await?;
        assert_eq!((saved.status, saved.name), (ProductStatus::Draft, product.name.clone()));
    }

    for (name, changes) in [
        ("One", grains("51")),
        ("Two", json!({ "releases": release("80"), "proof": "80" })),
    ] {
        let mut changes = changes;
        changes["name"] = json!(name);
        approve(&app, &draft().await?, changes)
            .await?
            .assert_redirect_to("/admin/catalog");
    }
    Ok(())
}

#[laravel::test]
async fn story_a_1_same_brand_and_name_is_explained(app: Application) -> laravel::Result<()> {
    let first = draft().await?;
    approve(&app, &first, json!({ "brand": "W.L. Tin", "name": "Six Year" })).await?;
    let second = draft().await?;

    let same = json!({ "brand": "WL TIN", "name": "six-year" });
    approve(&app, &second, same.clone()).await?.assert_invalid_messages(&[(
        "name",
        "The catalog already has an approved whiskey with this brand and name. Merge the two, or change the name.",
    )]);
    assert_eq!(stored(&second).await?.status, ProductStatus::Draft);

    // As a draft it's fine: the admin can still merge it.
    let form = review_form(&second, same).await?;
    submit(
        &app,
        &admin().await?,
        "PUT",
        &format!("/admin/catalog/{}", second.id),
        &form,
    )
    .await
    .assert_session_has("status", "Your changes are saved.");
    Ok(())
}

#[laravel::test]
async fn story_a_1_rejected_can_be_approved_later(app: Application) -> laravel::Result<()> {
    let product = Product::factory().create().status(ProductStatus::Rejected).await?;
    suggested_by(&User::factory().create().await?, &product).await?;
    let admin = admin().await?;
    let path = format!("/admin/catalog/{}", product.id);
    let reason = json!({ "shown_version": version(&product).await?, "reason": "Never heard of it." });
    submit(&app, &admin, "POST", &format!("{path}/rejection"), &reason).await;

    // Saving alone keeps it rejected, and the reason with it.
    let form = review_form(&product, json!({})).await?;
    submit(&app, &admin, "PUT", &path, &form).await;
    let saved = stored(&product).await?;
    assert_eq!(saved.status, ProductStatus::Rejected);
    assert!(saved.submission.as_ref().unwrap().rejection_reason.is_some());

    approve(&app, &product, json!({}))
        .await?
        .assert_redirect_to("/admin/catalog");
    let saved = stored(&product).await?;
    assert_eq!(saved.status, ProductStatus::Approved);
    assert_eq!(saved.submission.as_ref().unwrap().rejection_reason, None);
    Ok(())
}

#[laravel::test]
async fn story_a_1_approved_must_stay_valid(app: Application) -> laravel::Result<()> {
    let product = Product::factory().approved().create().await?;
    let admin = admin().await?;
    let path = format!("/admin/catalog/{}", product.id);

    let broken = review_form(&product, json!({ "proof": "79" })).await?;
    submit(&app, &admin, "PUT", &path, &broken)
        .await
        .assert_invalid(&["proof"]);
    let good = review_form(&product, json!({ "proof": "91" })).await?;
    submit(&app, &admin, "PUT", &path, &good)
        .await
        .assert_redirect_to(&path);

    let saved = stored(&product).await?;
    assert_eq!(
        (saved.status, saved.proof),
        (ProductStatus::Approved, Decimal::from(91))
    );
    Ok(())
}

#[laravel::test]
async fn story_a_1_nothing_public_unapproved(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let person = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    let product = draft().await?;
    let kept = Product::factory().approved().create().await?;
    suggested_by(&person, &product).await?;
    let path = format!("/admin/catalog/{}", product.id);

    assert_eq!(seen_by(&stranger).await?, [kept.id]);
    app.get(&path).acting_as(&person).await.assert_forbidden();

    let form = review_form(&product, json!({})).await?;
    submit(&app, &admin, "PUT", &path, &form).await;
    assert_eq!(seen_by(&stranger).await?, [kept.id], "saved, not approved");

    let form = json!({ "shown_version": version(&product).await?, "reason": "Not yet." });
    submit(&app, &admin, "POST", &format!("{path}/rejection"), &form).await;
    assert_eq!(seen_by(&stranger).await?, [kept.id], "rejected");
    assert_eq!(
        seen_by(&person).await?,
        [product.id, kept.id],
        "still there for the person who sent it"
    );

    approve(&app, &product, json!({})).await?;
    assert_eq!(seen_by(&stranger).await?, [product.id, kept.id], "approved");

    let form = json!({
        "shown_version": version(&product).await?,
        "shown_kept_version": version(&kept).await?,
    });
    submit(&app, &admin, "POST", &format!("{path}/merge/{}", kept.id), &form).await;
    assert_eq!(seen_by(&stranger).await?, [kept.id], "merged");
    assert_eq!(seen_by(&person).await?, [kept.id], "merged");
    Ok(())
}

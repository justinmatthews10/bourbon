mod common;

use app::catalog::merge::merge;
use app::models::{Availability, Product, ProductStatus};
use laravel::model::update;
use laravel::prelude::*;
use laravel::testing::TestCommandResult;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use common::{admin, review_form, submit};

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/catalog-drafts");

async fn import(app: &Application) {
    app.command_args(["catalog:import", FIXTURES]).await.assert_successful();
}

async fn approve(app: &Application, test: &str, list: Value) -> TestCommandResult {
    let path = std::env::temp_dir().join(format!("bourbon-{test}-{}.json", std::process::id()));
    std::fs::write(&path, list.to_string()).unwrap();
    let command = app.command_args(["catalog:approve", path.to_str().unwrap()]).await;
    std::fs::remove_file(path).unwrap();
    command
}

async fn bourbon(name: &str) -> laravel::Result<Product> {
    Product::query().filter(Product::name.eq(name)).first_or_fail().await
}

#[laravel::test]
async fn story_a_1_approves_only_what_is_on_the_list(app: Application) -> laravel::Result<()> {
    import(&app).await;
    let list = json!({ "copper-lantern-bonded.json": "allocated" });
    approve(&app, "listed", list.clone())
        .await
        .assert_successful()
        .assert_output_contains("Approved 1. Availability changed: 0. Already decided: 0. With problems: 0.");

    let listed = bourbon("Copper Lantern Bonded").await?;
    assert_eq!(listed.status, ProductStatus::Approved);
    assert_eq!(listed.availability, Some(Availability::Allocated));
    assert_eq!(bourbon("Quiet Creek Wheated").await?.status, ProductStatus::Draft);

    approve(&app, "listed-again", list)
        .await
        .assert_successful()
        .assert_output_contains("Approved 0. Availability changed: 0. Already decided: 1. With problems: 0.");
    Ok(())
}

#[laravel::test]
async fn story_a_1_what_an_admin_decided_stands(app: Application) -> laravel::Result<()> {
    import(&app).await;
    let mut rejected = bourbon("Copper Lantern Bonded").await?;
    update!(rejected {
        status: ProductStatus::Rejected
    })
    .await?;
    let mut edited = bourbon("Quiet Creek Wheated").await?;
    let later = edited.updated_at.plus(1.minutes());
    update!(edited { updated_at: later }).await?;

    let list = json!({ "copper-lantern-bonded.json": "wide", "quiet-creek-wheated.json": "wide" });
    approve(&app, "decided", list)
        .await
        .assert_successful()
        .assert_output_contains("Approved 0. Availability changed: 0. Already decided: 2. With problems: 0.");

    assert_eq!(bourbon("Copper Lantern Bonded").await?.status, ProductStatus::Rejected);
    assert_eq!(bourbon("Quiet Creek Wheated").await?.status, ProductStatus::Draft);
    Ok(())
}

#[laravel::test]
async fn story_a_1_problems_on_the_list_are_reported(app: Application) -> laravel::Result<()> {
    import(&app).await;
    let mut weak = bourbon("Copper Lantern Bonded").await?;
    let version = weak.updated_at;
    update!(weak {
        proof: "90".parse::<laravel::numeric::Decimal>()?,
        updated_at: version
    })
    .await?;
    let taken = bourbon("Quiet Creek Wheated").await?;
    Product::factory()
        .approved()
        .state(move |product, _| product.name(taken.name.clone()).brand(taken.brand.clone()))
        .create()
        .await?;

    let list = json!({
        "copper-lantern-bonded.json": "wide",
        "quiet-creek-wheated.json": "wide",
        "never-imported.json": "wide",
    });
    approve(&app, "problems", list)
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("copper-lantern-bonded.json: Bottled-in-bond is exactly 100 proof.")
        .assert_error_output_contains("never-imported.json: Not imported yet.")
        .assert_error_output_contains(
            "quiet-creek-wheated.json: The catalog already has a bourbon with this brand and name.",
        )
        .assert_output_contains("Approved 0. Availability changed: 0. Already decided: 0. With problems: 3.");
    Ok(())
}

#[laravel::test]
async fn story_a_1_a_changed_list_reaches_what_no_admin_touched(app: Application) -> laravel::Result<()> {
    import(&app).await;
    let list = json!({ "copper-lantern-bonded.json": "allocated", "quiet-creek-wheated.json": "wide" });
    approve(&app, "first-list", list).await.assert_successful();
    app.travel(1.minutes());
    let edited = bourbon("Quiet Creek Wheated").await?;
    let form = review_form(&edited, json!({ "name": edited.name, "brand": edited.brand })).await?;
    let path = format!("/admin/catalog/{}", edited.id);
    submit(&app, &admin().await?, "PUT", &path, &form).await;
    assert!(bourbon("Quiet Creek Wheated").await?.updated_at > edited.updated_at);

    let list = json!({ "copper-lantern-bonded.json": "discontinued", "quiet-creek-wheated.json": "limited" });
    approve(&app, "changed-list", list.clone())
        .await
        .assert_successful()
        .assert_output_contains("Approved 0. Availability changed: 1. Already decided: 1. With problems: 0.");
    let changed = bourbon("Copper Lantern Bonded").await?;
    assert_eq!(changed.availability, Some(Availability::Discontinued));
    assert_eq!(
        bourbon("Quiet Creek Wheated").await?.availability,
        Some(Availability::Wide)
    );

    approve(&app, "same-list", list)
        .await
        .assert_output_contains("Approved 0. Availability changed: 0. Already decided: 2. With problems: 0.");
    Ok(())
}

#[laravel::test]
async fn story_a_1_a_changed_list_leaves_a_merged_entry_alone(app: Application) -> laravel::Result<()> {
    import(&app).await;
    approve(
        &app,
        "before-merge",
        json!({ "copper-lantern-bonded.json": "allocated" }),
    )
    .await
    .assert_successful();
    app.travel(1.minutes());
    let kept = bourbon("Copper Lantern Bonded").await?;
    let twin = Product::factory().create().await?;
    merge((twin.id, Some(twin.updated_at)), (kept.id, Some(kept.updated_at))).await?;
    assert_eq!(Product::find_or_fail(twin.id).await?.merged_into_id, Some(kept.id));

    approve(
        &app,
        "after-merge",
        json!({ "copper-lantern-bonded.json": "discontinued" }),
    )
    .await
    .assert_output_contains("Approved 0. Availability changed: 0. Already decided: 1. With problems: 0.");
    Ok(())
}

/// The real list and the real drafts, which are what the hosted site gets.
#[laravel::test]
async fn story_a_1_every_real_bourbon_goes_in(app: Application) -> laravel::Result<()> {
    app.command("catalog:import").await.assert_successful();
    app.command("catalog:approve")
        .await
        .assert_successful()
        .assert_output_contains("With problems: 0.");
    let waiting = Product::query()
        .filter(Product::status.ne(ProductStatus::Approved))
        .count()
        .await?;
    assert_eq!(waiting, 0);
    // The owner's choice (2026-12-27), although it still comes out every year.
    let birthday = bourbon("Old Forester Birthday Bourbon").await?;
    assert_eq!(birthday.availability, Some(Availability::Discontinued));
    Ok(())
}

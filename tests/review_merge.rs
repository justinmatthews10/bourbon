mod common;

use app::models::{Availability, Product, ProductAlias, ProductStatus, Release, ReleaseKind, Style, User};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use common::{admin, review_form, stored, submit, version};

async fn approved(brand: &str, name: &str) -> laravel::Result<Product> {
    Product::factory().approved().create().brand(brand).name(name).await
}

async fn alias(product: &Product, name: &str) -> laravel::Result<ProductAlias> {
    create!(ProductAlias::factory() { product: product, name: name }).await
}

async fn release(product: &Product, kind: ReleaseKind, label: &str, proof: Option<i64>) -> laravel::Result<Release> {
    create!(Release::factory() { product: product, kind: kind, label: label, proof: proof.map(Decimal::from) }).await
}

async fn merge(app: &Application, from: &Product, kept: &Product) -> laravel::Result<TestResponse> {
    let versions = json!({ "shown_version": version(from).await?, "shown_kept_version": version(kept).await? });
    merge_shown(app, from, kept, &versions).await
}

async fn merge_shown(app: &Application, from: &Product, kept: &Product, form: &Value) -> laravel::Result<TestResponse> {
    let path = format!("/admin/catalog/{}/merge/{}", from.id, kept.id);
    Ok(submit(app, &admin().await?, "POST", &path, form).await)
}

fn alias_names(product: &Product) -> Vec<String> {
    let mut names: Vec<_> = product.aliases.iter().map(|alias| alias.name.clone()).collect();
    names.sort();
    names
}

fn labels(product: &Product) -> Vec<(u64, String, Option<Decimal>)> {
    let mut labels: Vec<_> = product
        .releases
        .iter()
        .map(|release| (release.id, release.label.clone(), release.proof.clone()))
        .collect();
    labels.sort_by_key(|label| label.0);
    labels
}

#[laravel::test]
async fn story_a_1_merge_moves_names_and_releases(app: Application) -> laravel::Result<()> {
    let kept = approved("Tin", "Weathervane").await?;
    let from = create!(Product::factory() { brand: "Tin", name: "Weather Vane", proof: Decimal::from(95) }).await?;
    for name in ["Vane", "T.W."] {
        alias(&kept, name).await?;
    }
    for name in ["TW", "weathervane!", "Old Vane", "Weather-Vane"] {
        alias(&from, name).await?;
    }
    let fall = release(&kept, ReleaseKind::Year, "Fall", None).await?;
    let dropped = release(&from, ReleaseKind::Year, "FALL", Some(99)).await?;
    let batch = release(&from, ReleaseKind::Batch, "Fall", None).await?;
    let pick = release(&from, ReleaseKind::Pick, "Barrel 7", Some(101)).await?;

    app.get(format!("/admin/catalog/{}/merge/{}", from.id, kept.id))
        .acting_as(&admin().await?)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Catalog/ConfirmMerge")
        .equals("entry.id", from.id)
        .equals("kept.id", kept.id)
        .equals("entry.version", version(&from).await?)
        .equals("kept.version", version(&kept).await?)
        .equals("new_aliases", json!(["Old Vane", "Weather Vane"]))
        .equals("moved_releases.0.id", batch.id)
        .equals("moved_releases.1.id", pick.id)
        .has_count("moved_releases", 2)
        .equals(
            "dropped_releases",
            json!([{ "id": dropped.id, "kind": "year", "label": "FALL", "proof": "99", "availability": null }]),
        )
        .equals("problems", json!([]));
    assert_eq!(stored(&from).await?.releases.len(), 3, "looking changes nothing");

    merge(&app, &from, &kept)
        .await?
        .assert_redirect_to(format!("/admin/catalog/{}", kept.id))
        .assert_session_has("status", "“Weather Vane” is merged into “Weathervane”.");

    let (from, kept, before) = (stored(&from).await?, stored(&kept).await?, kept);
    assert_eq!(
        (from.status, from.merged_into_id),
        (ProductStatus::Merged, Some(kept.id))
    );
    assert!(from.aliases.is_empty() && from.releases.is_empty());
    assert_eq!(alias_names(&kept), ["Old Vane", "T.W.", "Vane", "Weather Vane"]);
    assert_eq!(
        labels(&kept),
        [
            (fall.id, "Fall".to_owned(), None),
            // It had its bourbon's 95 proof, and that's still what's on the label.
            (batch.id, "Fall".to_owned(), Some(Decimal::from(95))),
            (pick.id, "Barrel 7".to_owned(), Some(Decimal::from(101))),
        ]
    );
    assert_eq!(
        (kept.status, &kept.name, &kept.proof),
        (ProductStatus::Approved, &before.name, &before.proof)
    );
    assert!(
        kept.updated_at > before.updated_at,
        "an old tab with the kept entry is out of date"
    );
    Ok(())
}

#[laravel::test]
async fn story_a_1_merge_leaves_a_shared_proof_and_availability_alone(app: Application) -> laravel::Result<()> {
    let kept = approved("Tin", "Weathervane").await?;
    let from = approved("Tin", "Weather Vane").await?;
    assert!(from.availability.is_some() && from.availability == kept.availability);
    release(&from, ReleaseKind::Batch, "One", None).await?;

    merge(&app, &from, &kept).await?;

    let moved = &stored(&kept).await?.releases[0];
    assert_eq!((&moved.proof, moved.availability), (&None, None));
    Ok(())
}

#[laravel::test]
async fn story_a_1_regression_merge_keeps_how_rare_a_release_is(app: Application) -> laravel::Result<()> {
    let kept = Product::factory()
        .approved()
        .create()
        .availability(Availability::Everyday)
        .await?;
    let from = Product::factory()
        .approved()
        .create()
        .availability(Availability::Discontinued)
        .await?;
    release(&from, ReleaseKind::Year, "2009", None).await?;
    let own = release(&from, ReleaseKind::Year, "2010", None).await?;
    update!(Release::query().filter(Release::id.eq(own.id)) { availability: Availability::Limited }).await?;

    merge(&app, &from, &kept).await?;

    let mut releases = stored(&kept).await?.releases.to_vec();
    releases.sort_by_key(|release| release.id);
    let availability: Vec<_> = releases.iter().map(|release| release.availability).collect();
    assert_eq!(
        availability,
        [Some(Availability::Discontinued), Some(Availability::Limited)]
    );
    Ok(())
}

#[laravel::test]
async fn story_a_1_regression_merge_search_for_punctuation_is_no_search(app: Application) -> laravel::Result<()> {
    let from = Product::factory().create().await?;
    approved("Tin", "Unrelated").await?;

    app.get(format!("/admin/catalog/{}/merge?q=%3F%21", from.id))
        .acting_as(&admin().await?)
        .await
        .assert_inertia()
        .equals("q", "")
        .has_count("found", 0);
    Ok(())
}

#[laravel::test]
async fn story_a_1_regression_merge_shows_what_a_dropped_release_had_from_its_bourbon(
    app: Application,
) -> laravel::Result<()> {
    let kept = approved("Tin", "Weathervane").await?;
    let from = Product::factory()
        .approved()
        .create()
        .proof(Decimal::from(100))
        .availability(Availability::Discontinued)
        .await?;
    release(&kept, ReleaseKind::Batch, "B-1", None).await?;
    release(&from, ReleaseKind::Batch, "B-1", None).await?;

    app.get(format!("/admin/catalog/{}/merge/{}", from.id, kept.id))
        .acting_as(&admin().await?)
        .await
        .assert_inertia()
        .equals("dropped_releases.0.proof", "100")
        .equals("dropped_releases.0.availability", "discontinued");
    Ok(())
}

#[laravel::test]
async fn story_a_1_merge_keeps_old_links_one_step_long(app: Application) -> laravel::Result<()> {
    let (first, second, third) = (
        approved("Tin", "One").await?,
        approved("Tin", "Two").await?,
        approved("Tin", "Three").await?,
    );
    merge(&app, &first, &second).await?;
    merge(&app, &second, &third).await?;

    for merged in [&first, &second] {
        assert_eq!(stored(merged).await?.merged_into_id, Some(third.id));
        app.get(format!("/admin/catalog/{}", merged.id))
            .acting_as(&admin().await?)
            .await
            .assert_redirect_to(format!("/admin/catalog/{}", third.id))
            .assert_session_has("status", format!("“{}” was merged into this entry.", merged.name));
    }
    assert_eq!(alias_names(&stored(&third).await?), ["One", "Two"]);
    Ok(())
}

#[laravel::test]
async fn story_a_1_merge_must_leave_the_kept_entry_valid(app: Application) -> laravel::Result<()> {
    let kept = Product::factory().approved().create();
    let kept = kept
        .styles(vec![Style::BottledInBond])
        .proof(Decimal::from(100))
        .await?;
    let from = Product::factory().create().await?;
    alias(&from, "Other").await?;
    release(&from, ReleaseKind::Batch, "One", None).await?;
    release(&from, ReleaseKind::Batch, "Two", Some(100)).await?;
    let path = format!("/admin/catalog/{}/merge/{}", from.id, kept.id);

    merge(&app, &from, &kept).await?.assert_redirect_to(&path);

    app.get(&path).acting_as(&admin().await?).await.assert_inertia().equals(
        "problems",
        json!(["One is 90 proof. Bottled-in-bond is exactly 100 proof."]),
    );
    let from = stored(&from).await?;
    assert_eq!(
        (from.status, from.aliases.len(), from.releases.len()),
        (ProductStatus::Draft, 1, 2)
    );
    assert!(stored(&kept).await?.releases.is_empty());
    Ok(())
}

#[laravel::test]
async fn story_a_1_merge_refuses_a_changed_entry(app: Application) -> laravel::Result<()> {
    // Both orders: the entries are checked in the order of their numbers.
    let first = approved("Tin", "One").await?;
    let second = approved("Tin", "Two").await?;
    let admin = admin().await?;

    for (from, kept) in [(&first, &second), (&second, &first)] {
        for changed in [from, kept] {
            let shown = json!({ "shown_version": version(from).await?, "shown_kept_version": version(kept).await? });
            let edit = review_form(changed, json!({ "name": changed.name, "brand": "Tin" })).await?;
            submit(&app, &admin, "PUT", &format!("/admin/catalog/{}", changed.id), &edit).await;

            merge_shown(&app, from, kept, &shown)
                .await?
                .assert_redirect_to(format!("/admin/catalog/{}", from.id))
                .assert_session_has(
                    "status",
                    "One of the two entries changed after you opened the page, so nothing was merged.",
                );
            assert_eq!(stored(from).await?.status, ProductStatus::Approved);
        }
    }
    merge(&app, &second, &first).await?;
    assert_eq!(stored(&second).await?.merged_into_id, Some(first.id));
    Ok(())
}

#[laravel::test]
async fn story_a_1_merge_only_into_another_approved_entry(app: Application) -> laravel::Result<()> {
    let from = approved("Tin", "One").await?;
    let draft = Product::factory().create().await?;
    let rejected = Product::factory().create().status(ProductStatus::Rejected).await?;
    let merged = approved("Tin", "Two").await?;
    let kept = approved("Tin", "Three").await?;
    merge(&app, &merged, &kept).await?;
    let choose = format!("/admin/catalog/{}/merge", from.id);

    for wrong in [&from, &draft, &rejected, &merged] {
        app.get(format!("{choose}/{}", wrong.id))
            .acting_as(&admin().await?)
            .await
            .assert_redirect_to(&choose)
            .assert_session_has("status", "That entry can't be the one to keep. Choose an approved one.");
        merge(&app, &from, wrong).await?;
        assert_eq!(stored(&from).await?.status, ProductStatus::Approved);
    }

    // One that's merged already stays where it is, and says so on the entry it's part of now.
    merge(&app, &merged, &from).await?;
    assert_eq!(stored(&merged).await?.merged_into_id, Some(kept.id));
    let form = review_form(&merged, json!({})).await?;
    let path = format!("/admin/catalog/{}", merged.id);
    submit(&app, &admin().await?, "PUT", &path, &form)
        .await
        .assert_session_has(
            "status",
            "This entry changed after you opened it, so nothing was saved. This is how it looks now.",
        );
    app.get(&path)
        .acting_as(&admin().await?)
        .with_session(json!({ "status": "Nothing was saved." }))
        .await
        .assert_redirect_to(format!("/admin/catalog/{}", kept.id))
        .assert_session_has("status", "Nothing was saved.");
    app.get(format!("{path}/merge"))
        .acting_as(&admin().await?)
        .await
        .assert_redirect_to(&path);
    Ok(())
}

#[laravel::test]
async fn story_a_1_merge_finds_the_entry_to_keep(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let from = create!(Product::factory() { brand: "Tin", name: "Weathervane" }).await?;
    alias(&from, "Vane Six").await?;
    let likely = approved("Tin", "vane six").await?;
    let other = approved("Moth", "Ember").await?;
    create!(Product::factory() { brand: "Tin", name: "Weathervane" }).await?;
    let found = async |query: &str, ids: Value| {
        app.get(format!("/admin/catalog/{}/merge{query}", from.id))
            .acting_as(&admin)
            .await
            .assert_ok()
            .assert_inertia()
            .component("Admin/Catalog/Merge")
            .satisfies("found", |found: Vec<Value>| {
                json!(found.iter().map(|product| product["id"].clone()).collect::<Vec<_>>()) == ids
            });
    };

    found("", json!([likely.id])).await;
    found("?q=ember+moth", json!([other.id])).await;
    found("?q=weathervane", json!([])).await;
    found("?q=em%00ber", json!([other.id])).await;
    found("?q=100%25", json!([])).await;
    app.get(format!("/admin/catalog/{}/merge?q={}", from.id, "x".repeat(101)))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("q", "x".repeat(100));

    for number in 0..20 {
        approved("Crowd", &format!("Number {number}")).await?;
    }
    app.get(format!("/admin/catalog/{}/merge?q=crowd", from.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("found", 20);
    Ok(())
}

#[laravel::test]
async fn story_a_1_merge_is_for_admins(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let (from, kept) = (approved("Tin", "One").await?, approved("Tin", "Two").await?);
    let form = json!({ "shown_version": version(&from).await?, "shown_kept_version": version(&kept).await? });

    submit(
        &app,
        &person,
        "POST",
        &format!("/admin/catalog/{}/merge/{}", from.id, kept.id),
        &form,
    )
    .await
    .assert_forbidden();

    assert_eq!(stored(&from).await?.status, ProductStatus::Approved);
    Ok(())
}

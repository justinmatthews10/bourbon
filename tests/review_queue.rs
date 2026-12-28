mod common;

use app::models::{Product, ProductAlias, ProductStatus, Release, Submission, User};
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

use common::{admin, review_form, stored, submit, suggested_by, version};

fn at(text: &str) -> Timestamp {
    text.parse().unwrap()
}

async fn named(name: &str, status: ProductStatus) -> laravel::Result<Product> {
    let product = Product::factory().approved().create();
    product.name(name).status(status).await
}

async fn names(app: &Application, admin: &User, path: &str) -> Vec<String> {
    let mut names = Vec::new();
    app.get(path)
        .acting_as(admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Catalog/Index")
        .satisfies("entries.data", |entries: Vec<Value>| {
            names = entries
                .iter()
                .map(|entry| entry["name"].as_str().unwrap().to_owned())
                .collect();
            true
        });
    names
}

#[laravel::test]
async fn story_a_1_admin_page_counts_waiting(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("waiting", 0);

    for status in [ProductStatus::Draft, ProductStatus::Approved, ProductStatus::Rejected] {
        named("Moth & Ember", status).await?;
    }
    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("waiting", 1);
    Ok(())
}

#[laravel::test]
async fn story_a_1_waiting_list_is_oldest_first(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    for (name, day) in [("Second", "02"), ("Third", "03"), ("First", "01")] {
        create!(Product::factory() { name: name, created_at: at(&format!("2026-01-{day}T12:00:00Z")) }).await?;
    }
    named("Approved", ProductStatus::Approved).await?;

    assert_eq!(
        names(&app, &admin, "/admin/catalog").await,
        ["First", "Second", "Third"]
    );
    assert_eq!(names(&app, &admin, "/admin/catalog?tab=nonsense").await.len(), 3);
    Ok(())
}

#[laravel::test]
async fn story_a_1_tabs_show_one_status_each(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    named("Bravo", ProductStatus::Approved).await?;
    named("Alpha", ProductStatus::Approved).await?;
    for (name, day) in [("Older", "01"), ("Newer", "02")] {
        let rejected = Product::factory().create().status(ProductStatus::Rejected);
        rejected
            .name(name)
            .updated_at(at(&format!("2026-01-{day}T12:00:00Z")))
            .await?;
    }

    assert_eq!(
        names(&app, &admin, "/admin/catalog?tab=approved").await,
        ["Alpha", "Bravo"]
    );
    assert_eq!(
        names(&app, &admin, "/admin/catalog?tab=rejected").await,
        ["Newer", "Older"]
    );
    assert!(names(&app, &admin, "/admin/catalog").await.is_empty());
    Ok(())
}

#[laravel::test]
async fn story_a_1_list_has_pages(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    for _ in 0..21 {
        named("Paper Canoe", ProductStatus::Rejected).await?;
    }

    assert_eq!(names(&app, &admin, "/admin/catalog?tab=rejected").await.len(), 20);
    assert_eq!(names(&app, &admin, "/admin/catalog?tab=rejected&page=2").await.len(), 1);
    app.get("/admin/catalog?tab=rejected")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .satisfies("entries.next_page_url", |url: String| {
            url.contains("tab=rejected") && url.contains("page=2")
        });
    // The page went away, for example because its last entry was approved.
    app.get("/admin/catalog?tab=rejected&page=3")
        .acting_as(&admin)
        .await
        .assert_redirect_contains("tab=rejected&page=2");
    Ok(())
}

#[laravel::test]
async fn story_a_1_list_says_where_each_came_from(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let person = create!(User::factory() { name: "Robin Taster", email: "robin@example.test" }).await?;
    let gone = User::factory().create().await?;
    let products = [
        named("From a person", ProductStatus::Draft).await?,
        named("From a file", ProductStatus::Draft).await?,
        named("From someone gone", ProductStatus::Draft).await?,
        named("From nowhere", ProductStatus::Draft).await?,
    ];
    suggested_by(&person, &products[0]).await?;
    create!(Submission {
        product: &products[1],
        draft_file: "tin-weathervane.json",
        proposed: json!({}),
        sources: vec!["https://tin.example".to_owned()],
    })
    .await?;
    suggested_by(&gone, &products[2]).await?;
    gone.delete().await?;

    let origins = [
        json!({ "kind": "person", "name": "Robin Taster" }),
        json!({ "kind": "draft_file", "name": "tin-weathervane.json" }),
        json!({ "kind": "deleted_account" }),
        json!({ "kind": "unknown" }),
    ];
    let list = app.get("/admin/catalog").acting_as(&admin).await;
    list.assert_dont_see("robin@example.test");
    for (index, (product, origin)) in products.iter().zip(origins).enumerate() {
        list.assert_inertia()
            .equals(&format!("entries.data.{index}.origin"), &origin);
        let page = app
            .get(format!("/admin/catalog/{}", product.id))
            .acting_as(&admin)
            .await;
        page.assert_inertia().equals("origin", &origin);
        page.assert_dont_see("robin@example.test");
    }
    Ok(())
}

#[laravel::test]
async fn story_a_1_review_page_shows_everything(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let product = create!(Product::factory() {
        name: "Tin Weathervane",
        brand: "Tin Weathervane",
        proof: "101.50".parse::<laravel::numeric::Decimal>().unwrap(),
        age_years: 6_i16,
    })
    .await?;
    create!(ProductAlias::factory() { product: &product, name: "TW Six" }).await?;
    let release = create!(Release::factory() { product: &product, label: "Batch 1" }).await?;
    create!(Submission {
        product: &product,
        proposed: json!({ "name": "tin wethervane" }),
        sources: ["https://tin.example/six", "javascript:alert(1)", "my uncle"]
            .map(str::to_owned)
            .to_vec(),
        rejection_reason: "Not a bourbon.",
    })
    .await?;

    app.get(format!("/admin/catalog/{}", product.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Catalog/Show")
        .equals("entry.proof", "101.5")
        .equals("entry.age_years", 6)
        .equals("entry.status", "draft")
        .equals("entry.version", version(&product).await?)
        .equals("entry.aliases", json!(["TW Six"]))
        .equals("entry.releases.0.id", release.id)
        .equals("entry.releases.0.label", "Batch 1")
        .equals("entry.releases.0.proof", Value::Null)
        .equals("proposed.name", "tin wethervane")
        .equals("rejection_reason", "Not a bourbon.")
        .equals(
            "sources",
            json!([
                { "text": "https://tin.example/six", "is_link": true },
                { "text": "javascript:alert(1)", "is_link": false },
                { "text": "my uncle", "is_link": false },
            ]),
        )
        .equals("duplicates", json!([]));
    app.get("/admin/catalog/999999999")
        .acting_as(&admin)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn story_a_1_review_page_lists_likely_duplicates(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let entry = |name: &'static str, status| {
        let product = Product::factory().approved().create();
        product.brand("W.L. Tin").name(name).status(status)
    };
    let product = entry("Six Year", ProductStatus::Draft).await?;
    create!(ProductAlias::factory() { product: &product, name: "Old Six" }).await?;
    let same_name = entry("six year!", ProductStatus::Approved).await?;
    let same_as_alias = entry("Old Six", ProductStatus::Draft).await?;
    entry("Seven Year", ProductStatus::Approved).await?;

    app.get(format!("/admin/catalog/{}", product.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("duplicates", 2)
        .equals("duplicates.0.id", same_name.id)
        .equals("duplicates.0.status", "approved")
        .equals("duplicates.1.id", same_as_alias.id);
    Ok(())
}

#[laravel::test]
async fn story_a_1_reject_with_and_without_a_reason(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let person = User::factory().create().await?;
    for reason in [json!("We only list bourbon."), json!(""), Value::Null] {
        let product = Product::factory().create().await?;
        suggested_by(&person, &product).await?;
        let form = json!({ "shown_version": version(&product).await?, "reason": reason });

        submit(
            &app,
            &admin,
            "POST",
            &format!("/admin/catalog/{}/rejection", product.id),
            &form,
        )
        .await
        .assert_redirect_to("/admin/catalog")
        .assert_session_has("status", format!("“{}” is rejected.", product.name));

        let rejected = stored(&product).await?;
        assert_eq!(rejected.status, ProductStatus::Rejected);
        assert!(rejected.updated_at > product.updated_at);
        let kept = rejected.submission.as_ref().unwrap().rejection_reason.clone();
        assert_eq!(kept, reason.as_str().filter(|text| !text.is_empty()).map(str::to_owned));
    }
    Ok(())
}

#[laravel::test]
async fn story_a_1_rejection_reason_can_be_corrected(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let product = named("Tin Weathervane", ProductStatus::Rejected).await?;
    let other = named("Nine Fence Posts", ProductStatus::Rejected).await?;
    for product in [&product, &other] {
        suggested_by(&admin, product).await?;
    }
    let path = format!("/admin/catalog/{}/rejection", product.id);

    let form = json!({ "shown_version": version(&product).await?, "reason": "a".repeat(501) });
    submit(&app, &admin, "POST", &path, &form)
        .await
        .assert_invalid(&["reason"]);
    let form = json!({ "shown_version": version(&product).await?, "reason": "two\nlines" });
    submit(&app, &admin, "POST", &path, &form)
        .await
        .assert_invalid(&["reason"]);
    let form = json!({ "shown_version": version(&product).await?, "reason": "a".repeat(500) });
    submit(&app, &admin, "POST", &path, &form)
        .await
        .assert_redirect_to("/admin/catalog");

    let reason = stored(&product)
        .await?
        .submission
        .as_ref()
        .unwrap()
        .rejection_reason
        .clone();
    assert_eq!(reason, Some("a".repeat(500)));
    let untouched = stored(&other)
        .await?
        .submission
        .as_ref()
        .unwrap()
        .rejection_reason
        .clone();
    assert_eq!(untouched, None);
    Ok(())
}

#[laravel::test]
async fn story_a_1_reject_refuses_a_changed_or_approved_entry(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let draft = named("Tin Weathervane", ProductStatus::Draft).await?;
    let approved = named("Moth & Ember", ProductStatus::Approved).await?;
    let old = version(&draft).await?;
    let edit = review_form(&draft, json!({ "description": "Newer." })).await?;
    submit(&app, &admin, "PUT", &format!("/admin/catalog/{}", draft.id), &edit).await;

    for (product, shown) in [
        (&draft, json!(old)),
        (&draft, Value::Null),
        (&approved, json!(version(&approved).await?)),
    ] {
        let path = format!("/admin/catalog/{}", product.id);
        let form = json!({ "shown_version": shown, "reason": "Old news." });
        submit(&app, &admin, "POST", &format!("{path}/rejection"), &form)
            .await
            .assert_redirect_to(&path)
            .assert_session_has(
                "status",
                "This entry changed after you opened it, so it wasn't rejected. This is how it looks now.",
            );
        assert_eq!(stored(product).await?.status, product.status);
    }
    Ok(())
}

#[laravel::test]
async fn story_a_1_sample_entries_are_never_public(app: Application) -> laravel::Result<()> {
    app.command("db:seed").await.assert_successful();
    let admin = User::query()
        .filter(User::email.eq("admin@example.test"))
        .first_or_fail()
        .await?;
    let other = User::query()
        .filter(User::email.eq("demo2@example.test"))
        .first_or_fail()
        .await?;

    // Three from `review_queue`, one from `analytics_shelf`.
    assert_eq!(names(&app, &admin, "/admin/catalog").await.len(), 4);
    assert_eq!(names(&app, &admin, "/admin/catalog?tab=rejected").await.len(), 1);
    let waiting = Product::status.is_in([ProductStatus::Draft, ProductStatus::Rejected]);
    assert_eq!(
        Product::query()
            .filter(waiting)
            .filter(Product::visible_to(&other))
            .count()
            .await?,
        0
    );
    Ok(())
}

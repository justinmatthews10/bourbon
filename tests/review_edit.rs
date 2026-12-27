mod common;

use app::models::{Availability, PriceRange, Product, ProductAlias, ProductStatus, Release, ReleaseKind, Style, User};
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::TestResponse;
use serde_json::{Value, json};

use common::{admin, review_form, stored, submit, suggested_by, version};

async fn draft() -> laravel::Result<Product> {
    Product::factory().create().await
}

/// Sends the review form with `changes`, for the entry as it is now.
async fn send(app: &Application, product: &Product, changes: Value) -> laravel::Result<TestResponse> {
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

fn label_and_proof(product: &Product) -> Vec<(u64, String, Option<String>)> {
    let mut releases: Vec<_> = product
        .releases
        .iter()
        .map(|release| {
            let proof = release.proof.as_ref().map(|proof| proof.normalized().to_string());
            (release.id, release.label.clone(), proof)
        })
        .collect();
    releases.sort();
    releases
}

fn alias_names(product: &Product) -> Vec<String> {
    let mut names: Vec<_> = product.aliases.iter().map(|alias| alias.name.clone()).collect();
    names.sort();
    names
}

#[laravel::test]
async fn story_a_1_save_keeps_every_field_without_approving(app: Application) -> laravel::Result<()> {
    let product = draft().await?;

    send(
        &app,
        &product,
        json!({
            "name": "  Moth & Ember ", "brand": "Moth", "distillery_name": "sourced (Made-Up Grain Co.)",
            "styles": ["wheated", "small_batch"], "proof": "101.25", "age_years": "7",
            "corn_percent": "70", "rye_percent": "0", "wheat_percent": "20", "barley_percent": "10",
            "price_range": "$$$", "availability": "allocated", "description": "Made up.",
            "aliases": "Moth Seven\r\n\r\n M&E \r\nmoth seven!",
            "releases": [
                { "id": "", "kind": "year", "label": "2024", "proof": "", "availability": "" },
                { "kind": "pick", "label": "Barrel 7", "proof": "110.5", "availability": "discontinued" },
            ],
        }),
    )
    .await?
    .assert_redirect_to(format!("/admin/catalog/{}", product.id))
    .assert_session_has("status", "Your changes are saved.");

    let saved = stored(&product).await?;
    assert_eq!(saved.status, ProductStatus::Draft);
    assert_eq!((saved.name.as_str(), saved.brand.as_str()), ("Moth & Ember", "Moth"));
    assert_eq!(saved.distillery_name, "sourced (Made-Up Grain Co.)");
    assert_eq!(*saved.styles, [Style::Wheated, Style::SmallBatch]);
    assert_eq!(saved.proof, "101.25".parse().unwrap());
    assert_eq!(saved.age_years, Some(7));
    let mashbill = [
        saved.corn_percent,
        saved.rye_percent,
        saved.wheat_percent,
        saved.barley_percent,
    ];
    assert_eq!(mashbill, [Some(70), Some(0), Some(20), Some(10)]);
    assert_eq!(saved.price_range, Some(PriceRange::Three));
    assert_eq!(saved.availability, Some(Availability::Allocated));
    assert_eq!(saved.description.as_deref(), Some("Made up."));
    assert_eq!(alias_names(&saved), ["M&E", "Moth Seven"]);
    let releases = label_and_proof(&saved);
    assert_eq!((releases[0].1.as_str(), &releases[0].2), ("2024", &None));
    assert_eq!(
        (releases[1].1.as_str(), releases[1].2.as_deref()),
        ("Barrel 7", Some("110.5"))
    );
    assert_eq!(saved.releases[1].availability, Some(Availability::Discontinued));
    assert_eq!(saved.releases[1].kind, ReleaseKind::Pick);
    Ok(())
}

#[laravel::test]
async fn story_a_1_save_can_empty_what_is_optional(app: Application) -> laravel::Result<()> {
    let product = draft().await?;
    let everything = json!({
        "age_years": "7", "corn_percent": "70", "rye_percent": "10", "wheat_percent": "10", "barley_percent": "10",
        "price_range": "$", "description": "Made up.", "aliases": "Moth", "releases": [{ "kind": "year", "label": "1" }],
    });
    send(&app, &product, everything).await?;
    assert_eq!(stored(&product).await?.releases.len(), 1);

    // A draft may break the label rules: 79 proof isn't a bourbon.
    let nothing = json!({ "proof": "79", "styles": null, "availability": "", "age_years": "", "corn_percent": "" });
    send(&app, &product, nothing)
        .await?
        .assert_session_has("status", "Your changes are saved.");

    let saved = stored(&product).await?;
    assert!(saved.styles.is_empty() && saved.aliases.is_empty() && saved.releases.is_empty());
    assert_eq!(
        (saved.age_years, saved.corn_percent, saved.barley_percent),
        (None, None, None)
    );
    assert_eq!(
        (saved.price_range, saved.availability, saved.description),
        (None, None, None)
    );
    Ok(())
}

#[laravel::test]
async fn story_a_1_mistakes_are_shown_next_to_the_field(app: Application) -> laravel::Result<()> {
    let product = draft().await?;
    let proof = "Enter the proof, from 80 to 200, with at most 2 decimals.";
    let release_proof = "Enter a number above 0, up to 200, with at most 2 decimals.";
    let grains = "Fill in all four grains, or leave all four empty.";
    let percent = "Enter a whole number from 0 to 100.";
    let age = "Enter whole years from 1 to 50, or leave it empty.";
    let long = "a".repeat(256);
    let release = |kind: &str, label: &str, proof: &str| json!([{ "kind": kind, "label": label, "proof": proof }]);

    for (changes, field, message) in [
        (json!({ "name": "" }), "name", "Enter the name."),
        (json!({ "name": "?!" }), "name", "Use at least one letter or number."),
        (json!({ "name": long }), "name", "Use 255 characters or fewer."),
        (
            json!({ "name": "a\u{0}b" }),
            "name",
            "Keep this on one line, with no tabs.",
        ),
        (json!({ "brand": " " }), "brand", "Enter the brand."),
        (json!({ "brand": "?" }), "brand", "Use at least one letter or number."),
        (
            json!({ "distillery_name": "" }),
            "distillery_name",
            "Enter the distillery.",
        ),
        (
            json!({ "distillery_name": "?" }),
            "distillery_name",
            "Use at least one letter or number.",
        ),
        (json!({ "styles": ["rye"] }), "styles.0", "styles"),
        (
            json!({ "styles": ["wheated", "wheated"] }),
            "styles",
            "Choose each style once.",
        ),
        (json!({ "proof": "" }), "proof", proof),
        (json!({ "proof": "0" }), "proof", proof),
        (json!({ "proof": "200.01" }), "proof", proof),
        (json!({ "proof": "90.001" }), "proof", proof),
        (json!({ "proof": "NaN" }), "proof", proof),
        (json!({ "proof": "strong" }), "proof", proof),
        (json!({ "age_years": "0" }), "age_years", age),
        (json!({ "age_years": "51" }), "age_years", age),
        (json!({ "age_years": "4.5" }), "age_years", age),
        (json!({ "corn_percent": "70" }), "rye_percent", grains),
        (json!({ "corn_percent": "70" }), "wheat_percent", grains),
        (json!({ "corn_percent": "70" }), "barley_percent", grains),
        (json!({ "rye_percent": "70" }), "corn_percent", grains),
        (json!({ "corn_percent": "101" }), "corn_percent", percent),
        (json!({ "rye_percent": "-1" }), "rye_percent", percent),
        (json!({ "wheat_percent": "x" }), "wheat_percent", percent),
        (json!({ "barley_percent": "1.5" }), "barley_percent", percent),
        (
            json!({ "corn_percent": "70", "rye_percent": "20", "wheat_percent": "0", "barley_percent": "11" }),
            "corn_percent",
            "The grains add up to more than 100%.",
        ),
        (
            json!({ "price_range": "cheap" }),
            "price_range",
            "Choose one from the list.",
        ),
        (
            json!({ "availability": "rare" }),
            "availability",
            "Choose one from the list.",
        ),
        (
            json!({ "description": "a".repeat(1001) }),
            "description",
            "Use 1000 characters or fewer.",
        ),
        (
            json!({ "description": "a\nb" }),
            "description",
            "Write one paragraph, with no line breaks.",
        ),
        (
            json!({ "aliases": "Fine\n?!" }),
            "aliases",
            "“?!”: Use at least one letter or number.",
        ),
        (json!({ "aliases": long }), "aliases", "Use 255 characters or fewer."),
        (
            json!({ "releases": release("year", "", "") }),
            "releases.0.label",
            "Enter what it says on the label.",
        ),
        (
            json!({ "releases": release("year", "?", "") }),
            "releases.0.label",
            "Use at least one letter or number.",
        ),
        (
            json!({ "releases": release("era", "1", "") }),
            "releases.0.kind",
            "Choose one from the list.",
        ),
        (
            json!({ "releases": release("year", "1", "0") }),
            "releases.0.proof",
            release_proof,
        ),
        (
            json!({ "releases": release("year", "1", "200.5") }),
            "releases.0.proof",
            release_proof,
        ),
        (
            json!({ "releases": release("year", "1", "9.999") }),
            "releases.0.proof",
            release_proof,
        ),
        (
            json!({ "releases": [{ "kind": "year", "label": "Batch İ" }, { "kind": "year", "label": "batch i" }] }),
            "releases.1.label",
            "This release is listed twice.",
        ),
        (
            json!({ "releases": [{ "kind": "year", "label": "Fall" }, { "kind": "year", "label": "FALL" }] }),
            "releases.1.label",
            "This release is listed twice.",
        ),
    ] {
        send(&app, &product, changes.clone())
            .await?
            .assert_redirect_back_with_errors(&[field])
            .assert_invalid_messages(&[(field, message)]);
        assert_eq!(stored(&product).await?.name, product.name, "{changes}");
    }
    Ok(())
}

#[laravel::test]
async fn story_a_1_limits_are_allowed(app: Application) -> laravel::Result<()> {
    let product = draft().await?;
    for changes in [
        json!({ "proof": "0.01", "age_years": "1", "name": "a".repeat(255), "description": "a".repeat(1000) }),
        json!({ "proof": "200", "age_years": "50", "aliases": "a".repeat(255) }),
        json!({ "corn_percent": "100", "rye_percent": "0", "wheat_percent": "0", "barley_percent": "0" }),
        json!({ "releases": [{ "kind": "year", "label": "Fall" }, { "kind": "batch", "label": "Fall" }] }),
    ] {
        send(&app, &product, changes)
            .await?
            .assert_session_has("status", "Your changes are saved.");
    }
    Ok(())
}

#[laravel::test]
async fn story_a_1_releases_are_changed_in_place(app: Application) -> laravel::Result<()> {
    let product = draft().await?;
    let mut ids = Vec::new();
    for label in ["One", "Two", "Three"] {
        ids.push(
            create!(Release::factory() { product: &product, label: label })
                .await?
                .id,
        );
    }
    let elsewhere = Release::factory().create().await?;

    // The first two swap labels, the third goes and a new one takes its label.
    let releases = json!([
        { "id": ids[0], "kind": "batch", "label": "Two" },
        { "id": ids[1].to_string(), "kind": "batch", "label": "One", "proof": "99" },
        { "kind": "batch", "label": "Three" },
    ]);
    send(&app, &product, json!({ "releases": releases }))
        .await?
        .assert_session_has("status", "Your changes are saved.");

    let saved = label_and_proof(&stored(&product).await?);
    assert_eq!(saved[0], (ids[0], "Two".to_owned(), None));
    assert_eq!(saved[1], (ids[1], "One".to_owned(), Some("99".to_owned())));
    assert_eq!(saved[2].1, "Three");
    assert!(saved.len() == 3 && saved[2].0 > elsewhere.id);

    let stolen = json!({ "releases": [{ "id": elsewhere.id, "kind": "batch", "label": "Mine" }] });
    send(&app, &product, stolen).await?.assert_not_found();
    let twice = json!({ "id": ids[0], "kind": "batch", "label": "A" });
    let again = json!({ "id": ids[0], "kind": "batch", "label": "B" });
    send(&app, &product, json!({ "releases": [twice, again] }))
        .await?
        .assert_not_found();
    assert_eq!(label_and_proof(&stored(&product).await?), saved);
    assert_ne!(elsewhere.fresh().await?.unwrap().label, "Mine");
    Ok(())
}

#[laravel::test]
async fn story_a_1_releases_can_swap_kinds(app: Application) -> laravel::Result<()> {
    let product = draft().await?;
    let mut ids = Vec::new();
    for kind in [ReleaseKind::Batch, ReleaseKind::Year] {
        ids.push(
            create!(Release::factory() { product: &product, kind: kind, label: "Fall" })
                .await?
                .id,
        );
    }

    let releases = json!([
        { "id": ids[0], "kind": "year", "label": "Fall" },
        { "id": ids[1], "kind": "batch", "label": "Fall" },
    ]);
    send(&app, &product, json!({ "releases": releases }))
        .await?
        .assert_session_has("status", "Your changes are saved.");

    let saved = stored(&product).await?;
    let kinds: Vec<_> = saved
        .releases
        .iter()
        .map(|release| (release.id, release.kind))
        .collect();
    assert_eq!(kinds, [(ids[0], ReleaseKind::Year), (ids[1], ReleaseKind::Batch)]);
    Ok(())
}

#[laravel::test]
async fn story_a_1_other_names_follow_the_form(app: Application) -> laravel::Result<()> {
    let product = draft().await?;
    let kept = create!(ProductAlias::factory() { product: &product, name: "Kept" }).await?;
    create!(ProductAlias::factory() { product: &product, name: "W.L. Tin" }).await?;
    create!(ProductAlias::factory() { product: &product, name: "Gone" }).await?;

    send(&app, &product, json!({ "aliases": "WL Tin\nKept" })).await?;

    let saved = stored(&product).await?;
    assert_eq!(alias_names(&saved), ["Kept", "WL Tin"]);
    assert!(saved.aliases.iter().any(|alias| alias.id == kept.id));
    Ok(())
}

#[laravel::test]
async fn story_a_1_old_tab_changes_nothing(app: Application) -> laravel::Result<()> {
    let product = draft().await?;
    let admin = admin().await?;
    let path = format!("/admin/catalog/{}", product.id);
    let old = version(&product).await?;
    // Only the other names change, which are in a table of their own.
    let form = review_form(&product, json!({})).await?;
    submit(&app, &admin, "PUT", &path, &form).await;
    send(&app, &product, json!({ "aliases": "Newer name" })).await?;

    for changes in [
        json!({ "shown_version": old, "name": "Older name" }),
        json!({ "shown_version": old, "name": "Older name", "approve": "true" }),
        json!({ "shown_version": null, "name": "Older name" }),
        // Told about the change, not about a mistake in values that are gone.
        json!({ "shown_version": old, "name": "" }),
        form,
    ] {
        send(&app, &product, changes)
            .await?
            .assert_redirect_to(&path)
            .assert_session_has(
                "status",
                "This entry changed after you opened it, so nothing was saved. This is how it looks now.",
            )
            .assert_valid(&["name"]);
        let saved = stored(&product).await?;
        assert_eq!(
            (saved.name.as_str(), saved.status),
            ("Tin Weathervane", ProductStatus::Draft)
        );
        assert_eq!(alias_names(&saved), ["Newer name"]);
    }
    Ok(())
}

/// What a form can't set, whatever is sent along.
#[laravel::test]
async fn sec_review_form_ignores_other_columns(app: Application) -> laravel::Result<()> {
    let product = draft().await?;
    let person = User::factory().create().await?;
    suggested_by(&person, &product).await?;
    let other = draft().await?;

    send(
        &app,
        &product,
        json!({ "status": "approved", "merged_into_id": other.id, "id": other.id }),
    )
    .await?;

    let saved = stored(&product).await?;
    assert_eq!((saved.status, saved.merged_into_id), (ProductStatus::Draft, None));
    assert_eq!(saved.submission.as_ref().unwrap().submitter_id, Some(person.id));
    assert_eq!(stored(&other).await?.name, other.name);
    Ok(())
}

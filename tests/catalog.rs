use app::models::{
    Availability, Image, ImageKind, PriceRange, Product, ProductAlias, ProductStatus, Release, ReleaseKind, Style,
    Submission, User,
};
use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use serde_json::json;

fn decimal(text: &str) -> Decimal {
    text.parse().unwrap()
}

fn assert_refused<T>(result: laravel::Result<T>, constraint: &str) {
    let error = result.err().expect("the database accepted it");
    assert!(error.to_string().contains(constraint), "{error}");
}

async fn bourbon(name: &str, brand: &str, distillery: &str) -> laravel::Result<Product> {
    Product::factory()
        .approved()
        .create()
        .name(name)
        .brand(brand)
        .distillery_name(distillery)
        .await
}

async fn suggest(product: &Product, user: &User) -> laravel::Result<Submission> {
    create!(Submission::factory() { product: product, submitter: user }).await
}

async fn found(text: &str, user: &User) -> laravel::Result<Vec<String>> {
    let products = Product::query()
        .filter(Product::visible_to(user))
        .scope(|query| Product::matching(query, text))
        .get()
        .await?;
    Ok(products.into_iter().map(|product| product.name).collect())
}

#[laravel::test]
async fn story_2_1_every_allowed_value_can_be_stored(_app: Application) -> laravel::Result<()> {
    for price_range in PriceRange::VARIANTS {
        create!(Product::factory() { price_range: *price_range }).await?;
    }
    for availability in Availability::VARIANTS {
        create!(Product::factory() { availability: *availability }).await?;
        create!(Release::factory() { availability: *availability }).await?;
    }
    for status in ProductStatus::VARIANTS {
        if *status == ProductStatus::Merged {
            let kept = Product::factory().create().await?;
            create!(Product::factory() { status: *status, merged_into: &kept }).await?;
        } else {
            create!(Product::factory() { status: *status, availability: Availability::Wide }).await?;
        }
    }
    for kind in ReleaseKind::VARIANTS {
        create!(Release::factory() { kind: *kind }).await?;
    }
    for kind in ImageKind::VARIANTS {
        create!(Image::factory() { kind: *kind }).await?;
    }
    let every_style = create!(Product::factory() { styles: Style::VARIANTS.to_vec() }).await?;
    assert_eq!(every_style.fresh().await?.unwrap().styles.len(), Style::VARIANTS.len());
    Ok(())
}

#[laravel::test]
async fn story_2_1_product_starts_as_a_draft(_app: Application) -> laravel::Result<()> {
    let product = Product::factory().create().await?;
    assert_eq!(product.status, ProductStatus::Draft);
    assert_eq!(product.availability, None);
    Ok(())
}

#[laravel::test]
async fn story_2_1_product_ranges(_app: Application) -> laravel::Result<()> {
    for proof in ["0.01", "200"] {
        create!(Product::factory() { proof: decimal(proof) }).await?;
    }
    for proof in ["0", "-1", "200.01"] {
        assert_refused(
            create!(Product::factory() { proof: decimal(proof) }).await,
            "products_proof_check",
        );
        assert_refused(
            create!(Release::factory() { proof: decimal(proof) }).await,
            "releases_proof_check",
        );
    }
    for age in [1_i16, 50] {
        create!(Product::factory() { age_years: age }).await?;
    }
    for age in [0_i16, 51] {
        assert_refused(
            create!(Product::factory() { age_years: age }).await,
            "products_age_years_check",
        );
    }
    for blank in ["", " ", "?!"] {
        assert_refused(create!(Product::factory() { name: blank }).await, "products_name_check");
        assert_refused(
            create!(Product::factory() { brand: blank }).await,
            "products_brand_check",
        );
        assert_refused(
            create!(Product::factory() { distillery_name: blank }).await,
            "products_distillery_name_check",
        );
        assert_refused(
            create!(ProductAlias::factory() { name: blank }).await,
            "product_aliases_name_check",
        );
    }
    assert_refused(create!(Release::factory() { label: " " }).await, "releases_label_check");
    Ok(())
}

#[laravel::test]
async fn story_2_1_mashbill_is_whole_or_undisclosed(_app: Application) -> laravel::Result<()> {
    let mashbill = |corn: Option<i16>, rye: Option<i16>, wheat: Option<i16>, barley: Option<i16>| {
        create!(Product::factory() {
            corn_percent: corn,
            rye_percent: rye,
            wheat_percent: wheat,
            barley_percent: barley,
        })
    };
    mashbill(None, None, None, None).await?;
    mashbill(Some(70), Some(0), Some(20), Some(10)).await?;
    mashbill(Some(70), Some(0), Some(20), Some(5)).await?;

    for (corn, rye, wheat, barley) in [
        (Some(70), Some(20), Some(10), None),
        (Some(70), None, None, None),
        (Some(70), Some(1), Some(20), Some(10)),
        (Some(80), Some(-1), Some(11), Some(10)),
    ] {
        assert_refused(mashbill(corn, rye, wheat, barley).await, "products_mashbill_check");
    }
    Ok(())
}

#[laravel::test]
async fn story_2_1_styles_are_known_and_listed_once(_app: Application) -> laravel::Result<()> {
    let product = Product::factory().create().await?;
    assert_refused(
        create!(Product::factory() { styles: vec![Style::Wheated, Style::Wheated] }).await,
        "products_styles_check",
    );
    for styles in [r#"["rye"]"#, r#"["bourbon", "rye"]"#, "[1]"] {
        let update = db::query!("update products set styles = {styles}::jsonb where id = {product.id}");
        assert_refused(update.update().await, "products_styles_check");
    }
    Ok(())
}

#[laravel::test]
async fn story_2_1_every_image_has_a_license_and_credit(_app: Application) -> laravel::Result<()> {
    assert_refused(create!(Image::factory() { license: " " }).await, "images_license_check");
    assert_refused(create!(Image::factory() { credit: "" }).await, "images_credit_check");
    assert_refused(create!(Image::factory() { path: "" }).await, "images_path_check");
    assert_refused(
        create!(Image::factory() { source_url: None::<String> }).await,
        "images_licensed_photo_check",
    );
    assert_refused(
        create!(Image::factory() { source_url: "javascript:alert(1)" }).await,
        "images_source_url_check",
    );

    let ours = create!(Image::factory() {
        kind: ImageKind::GenericIllustration,
        source_url: None::<String>,
        license: "Our own work",
    })
    .await?;
    assert_refused(
        create!(Image::factory() { product_id: ours.product_id }).await,
        "images_product_id_unique",
    );
    Ok(())
}

#[laravel::test]
async fn story_2_2_release_labels_are_unique_within_a_product(_app: Application) -> laravel::Result<()> {
    let product = Product::factory().create().await?;
    let release = |product: &Product, kind, label: &str| create!(Release::factory() { product: product, kind: kind, label: label });

    release(&product, ReleaseKind::Batch, "Batch 1.5").await?;
    release(&product, ReleaseKind::Batch, "Batch 15").await?;
    release(&product, ReleaseKind::Pick, "Batch 1.5").await?;
    release(&Product::factory().create().await?, ReleaseKind::Batch, "Batch 1.5").await?;
    assert_refused(
        release(&product, ReleaseKind::Batch, "BATCH 1.5").await,
        "releases_label_unique",
    );
    Ok(())
}

#[laravel::test]
async fn story_a_1_approval_needs_availability_and_a_style(_app: Application) -> laravel::Result<()> {
    let mut product = Product::factory().create().await?;
    assert_refused(
        update!(product {
            status: ProductStatus::Approved
        })
        .await,
        "products_approved_check",
    );
    assert_refused(
        update!(product {
            status: ProductStatus::Approved,
            availability: Availability::Wide,
            styles: Vec::<Style>::new(),
        })
        .await,
        "products_approved_check",
    );
    let mut product = product.fresh().await?.unwrap();
    update!(product {
        status: ProductStatus::Approved,
        availability: Availability::Wide
    })
    .await?;
    Ok(())
}

#[laravel::test]
async fn story_a_1_the_same_bourbon_is_approved_only_once(_app: Application) -> laravel::Result<()> {
    bourbon("Weller Special Reserve", "W.L. Weller", "Buffalo Trace").await?;
    bourbon("Weller Special Reserve", "Another Brand", "Buffalo Trace").await?;
    let draft = Product::factory()
        .create()
        .name("WELLER Special-Reserve")
        .brand("WL Weller")
        .await?;

    let mut draft = draft.fresh().await?.unwrap();
    assert_refused(
        update!(draft {
            status: ProductStatus::Approved,
            availability: Availability::Wide
        })
        .await,
        "products_approved_name_unique",
    );
    Ok(())
}

#[laravel::test]
async fn story_a_1_a_merged_product_names_the_one_kept(_app: Application) -> laravel::Result<()> {
    let kept = Product::factory().create().await?;
    let mut merged = Product::factory().create().await?;

    assert_refused(
        update!(merged {
            status: ProductStatus::Merged
        })
        .await,
        "products_merged_check",
    );
    let mut merged = merged.fresh().await?.unwrap();
    assert_refused(update!(merged { merged_into: &kept }).await, "products_merged_check");
    let mut merged = merged.fresh().await?.unwrap();
    let itself = merged.id;
    assert_refused(
        update!(merged {
            status: ProductStatus::Merged,
            merged_into_id: itself
        })
        .await,
        "products_merged_check",
    );
    let mut merged = merged.fresh().await?.unwrap();
    update!(merged {
        status: ProductStatus::Merged,
        merged_into: &kept
    })
    .await?;

    assert_refused(kept.delete().await, "products_merged_into_id_foreign");
    Ok(())
}

#[laravel::test]
async fn story_0_3_keeps_submissions_without_the_submitter(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let approved = Product::factory().approved().create().await?;
    let waiting = Product::factory().create().await?;
    let others = suggest(&Product::factory().create().await?, &User::factory().create().await?).await?;
    for product in [&approved, &waiting] {
        suggest(product, &user).await?;
    }

    user.delete().await?;

    for product in [&approved, &waiting] {
        app.assert_database_has("submissions", json!({ "product_id": product.id, "submitter_id": null }))
            .await;
        assert_eq!(product.fresh().await?.unwrap().status, product.status);
    }
    assert_eq!(others.fresh().await?.unwrap().submitter_id, others.submitter_id);
    Ok(())
}

#[laravel::test]
async fn story_2_5_a_submission_has_one_origin_and_one_product(_app: Application) -> laravel::Result<()> {
    let submission = Submission::factory().create().await?;
    assert_refused(
        create!(Submission::factory() { product_id: submission.product_id }).await,
        "submissions_product_id_unique",
    );
    let sources = vec!["https://example.test".to_owned()];
    assert_refused(
        create!(Submission::factory() { draft_file: "a.json", sources: &sources }).await,
        "submissions_origin_check",
    );
    assert_refused(
        create!(Submission::factory() { submitter_id: None::<u64>, draft_file: "a.json" }).await,
        "submissions_draft_sources_check",
    );
    assert_refused(
        create!(Submission::factory() { proposed: json!([]) }).await,
        "submissions_proposed_check",
    );
    Ok(())
}

#[laravel::test]
async fn story_2_1_finds_by_name_brand_distillery_and_alias(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let weller = bourbon("Special Reserve", "W.L. Weller", "Buffalo Trace").await?;
    bourbon("Blanton’s Single Barrel", "Blanton's", "Buffalo Trace").await?;
    bourbon("Batch 1.5", "Quiet Creek", "Made-Up Hollow").await?;
    create!(ProductAlias::factory() { product: &weller, name: "Weller SR" }).await?;

    for text in [
        "spec",
        "RESERVE",
        "wl weller",
        "W.L. Weller",
        "weller sr",
        "trace weller",
        "  ell  ",
    ] {
        assert_eq!(found(text, &user).await?, ["Special Reserve"], "{text}");
    }
    for text in ["blantons", "blanton's", "Blanton’s", "BLANTON'S trace"] {
        assert_eq!(found(text, &user).await?, ["Blanton’s Single Barrel"], "{text}");
    }
    assert_eq!(
        found("buffalo", &user).await?,
        ["Blanton’s Single Barrel", "Special Reserve"]
    );
    assert_eq!(found("made-up", &user).await?, ["Batch 1.5"]);
    assert_eq!(found("1.5", &user).await?, ["Batch 1.5"]);
    for text in ["15", "weller creek", "%zz", "100%off", "blamton"] {
        assert_eq!(found(text, &user).await?, [""; 0], "{text}");
    }
    assert_eq!(found("", &user).await?.len(), 3);
    Ok(())
}

#[laravel::test]
async fn story_2_1_best_matches_come_first(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    bourbon("A Creek in the Middle", "Someone", "Somewhere").await?;
    bourbon("Zebra", "Creek Brothers", "Somewhere").await?;
    bourbon("Creek Zero", "Someone", "Somewhere").await?;
    bourbon("Creek", "Someone", "Somewhere").await?;
    let nickname = bourbon("Yonder", "Someone", "Somewhere").await?;
    create!(ProductAlias::factory() { product: &nickname, name: "creek" }).await?;
    let longer = bourbon("Walnut", "Someone", "Somewhere").await?;
    create!(ProductAlias::factory() { product: &longer, name: "Creekside" }).await?;

    assert_eq!(
        found("Creek", &user).await?,
        [
            "Creek",
            "Yonder",
            "Creek Zero",
            "Walnut",
            "Zebra",
            "A Creek in the Middle"
        ]
    );
    Ok(())
}

#[laravel::test]
async fn story_2_5_only_the_submitter_finds_an_unapproved_bourbon(_app: Application) -> laravel::Result<()> {
    let submitter = User::factory().create().await?;
    let other = User::factory().create().await?;
    let mut product = create!(Product::factory() { name: "Hidden Hollow" }).await?;
    assert_eq!(found("hidden", &submitter).await?, [""; 0], "a draft nobody suggested");

    suggest(&product, &submitter).await?;
    assert_eq!(found("hidden", &submitter).await?, ["Hidden Hollow"]);
    assert_eq!(found("hidden", &other).await?, [""; 0]);

    update!(product {
        status: ProductStatus::Rejected
    })
    .await?;
    assert_eq!(found("hidden", &submitter).await?, ["Hidden Hollow"]);
    assert_eq!(found("hidden", &other).await?, [""; 0]);

    update!(product {
        status: ProductStatus::Approved,
        availability: Availability::Wide
    })
    .await?;
    assert_eq!(found("hidden", &other).await?, ["Hidden Hollow"]);
    Ok(())
}

#[laravel::test]
async fn story_a_1_finds_likely_duplicates(_app: Application) -> laravel::Result<()> {
    let weller = bourbon("Weller Special Reserve", "W.L. Weller", "Buffalo Trace").await?;
    create!(ProductAlias::factory() { product: &weller, name: "Weller SR" }).await?;
    let ids = async |brand: &str, name: &str, aliases: &[&str]| {
        let aliases: Vec<_> = aliases.iter().map(ToString::to_string).collect();
        Product::duplicates_of(brand, name, &aliases).pluck(Product::id).await
    };

    assert_eq!(ids("WL Weller", "weller special-reserve", &[]).await?, [weller.id]);
    assert_eq!(ids("WL Weller", "Weller S.R.", &[]).await?, [weller.id]);
    assert_eq!(
        ids("WL Weller", "Green Label", &["Weller Special Reserve"]).await?,
        [weller.id]
    );
    assert_eq!(ids("WL Weller", "Weller Antique", &["Weller SR"]).await?, [0; 0]);
    assert_eq!(ids("Other", "Weller Special Reserve", &[]).await?, [0; 0]);

    let mut weller = weller;
    update!(weller {
        status: ProductStatus::Rejected
    })
    .await?;
    assert_eq!(ids("WL Weller", "Weller Special Reserve", &[]).await?, [0; 0]);
    update!(weller {
        status: ProductStatus::Draft
    })
    .await?;
    assert_eq!(ids("WL Weller", "Weller Special Reserve", &[]).await?, [weller.id]);
    Ok(())
}

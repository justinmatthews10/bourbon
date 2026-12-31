use app::models::{
    Availability, Image, ImageKind, PriceRange, Product, ProductAlias, ProductStatus, Release, ReleaseKind, Style,
    Submission, User,
};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn decimal(text: &str) -> Decimal {
    text.parse().unwrap()
}

async fn person() -> laravel::Result<User> {
    User::factory().create().await
}

async fn approved(name: &str) -> laravel::Result<Product> {
    Product::factory()
        .approved()
        .create()
        .name(name)
        .brand("Copper Lantern")
        .distillery_name("Made-Up Hollow")
        .await
}

async fn merged_into(kept: &Product) -> laravel::Result<Product> {
    create!(Product::factory() { status: ProductStatus::Merged, merged_into: kept }).await
}

async fn open(app: &Application, user: &User, path: &str) -> TestResponse {
    app.get(path).acting_as(user).await
}

/// The names on a search page, in order.
async fn names(app: &Application, user: &User, path: &str) -> Vec<String> {
    let mut names = Vec::new();
    open(app, user, path)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Catalog/Index")
        .satisfies("products.data", |found: Vec<Value>| {
            names = found
                .iter()
                .map(|product| product["name"].as_str().unwrap().to_owned())
                .collect();
            true
        });
    names
}

#[laravel::test]
async fn sec_catalog_needs_a_login(app: Application) -> laravel::Result<()> {
    let product = approved("Old Windmill").await?;
    for path in ["/catalog".to_owned(), format!("/catalog/{}", product.id)] {
        app.get(&path).await.assert_redirect_to("/login");
        open(&app, &person().await?, &path)
            .await
            .assert_ok()
            .assert_header("cache-control", "no-store");
    }
    Ok(())
}

#[laravel::test]
async fn story_2_1_results_show_image_proof_age(app: Application) -> laravel::Result<()> {
    let user = person().await?;
    let aged = create!(Product::factory().approved() {
        name: "Amber Mill",
        brand: "Copper Lantern",
        styles: vec![Style::Wheated, Style::SmallBatch],
        proof: decimal("114.30"),
        age_years: 6_i16,
        availability: Availability::Allocated,
    })
    .await?;
    create!(Image::factory() { product: &aged, path: "products/amber.jpg" }).await?;
    let plain = create!(Product::factory().approved() { name: "Birch Mill", proof: decimal("100.00") }).await?;
    create!(Image::factory() { product: &plain, kind: ImageKind::GenericIllustration }).await?;

    open(&app, &user, "/catalog?q=mill")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Catalog/Index")
        .equals("q", "mill")
        .equals("products.total", 2)
        .satisfies("products.data.0.photo_url", |url: String| {
            url.ends_with("/storage/products/amber.jpg")
        })
        .equals("products.data.0.id", aged.id)
        .equals("products.data.0.name", "Amber Mill")
        .equals("products.data.0.brand", "Copper Lantern")
        .equals("products.data.0.styles", json!(["wheated", "small_batch"]))
        .equals("products.data.0.proof", "114.3")
        .equals("products.data.0.age_years", 6)
        .equals("products.data.0.availability", "allocated")
        .equals("products.data.0.review", Value::Null)
        .equals("products.data.1.photo_url", Value::Null)
        .equals("products.data.1.proof", "100")
        .equals("products.data.1.age_years", Value::Null);
    Ok(())
}

#[laravel::test]
async fn story_2_1_searches_in_any_order_with_the_best_match_first(app: Application) -> laravel::Result<()> {
    let user = person().await?;
    approved("A Very Old Windmill").await?;
    approved("Old Windmill Reserve").await?;
    approved("Old Windmill").await?;
    approved("Quiet Creek").await?;

    assert_eq!(
        names(&app, &user, "/catalog?q=old+WINDMILL").await,
        ["Old Windmill", "Old Windmill Reserve", "A Very Old Windmill"]
    );
    assert_eq!(names(&app, &user, "/catalog?q=creek,+quiet!").await, ["Quiet Creek"]);
    assert_eq!(names(&app, &user, "/catalog?q=nothing").await, [""; 0]);
    Ok(())
}

#[laravel::test]
async fn story_2_1_no_search_lists_everything_by_name(app: Application) -> laravel::Result<()> {
    let user = person().await?;
    approved("Quiet Creek").await?;
    approved("Amber Mill").await?;

    for path in ["/catalog", "/catalog?q=", "/catalog?q=%20", "/catalog?q=%3F%21"] {
        assert_eq!(names(&app, &user, path).await, ["Amber Mill", "Quiet Creek"], "{path}");
    }
    Ok(())
}

#[laravel::test]
async fn sec_search_survives_odd_input(app: Application) -> laravel::Result<()> {
    let user = person().await?;
    approved("Old Windmill").await?;

    assert_eq!(names(&app, &user, "/catalog?q=old%00windmill").await, ["Old Windmill"]);
    let too_long = format!("/catalog?q=old{}zzz", "+".repeat(100));
    assert_eq!(names(&app, &user, &too_long).await, ["Old Windmill"]);
    for path in [
        "/catalog?q=%FF%FE",
        "/catalog?q=%27%3B%20drop%20table%20products%3B--",
        "/catalog?q[]=old",
        "/catalog?q=old&q=windmill",
        "/catalog?q=%F0%9F%A5%83+%E2%80%AE",
        "/catalog?page=0",
        "/catalog?page=-1",
        "/catalog?page=abc",
    ] {
        open(&app, &user, path).await.assert_ok();
    }
    open(&app, &user, &format!("/catalog?q={}", "a+".repeat(3000)))
        .await
        .assert_ok()
        .assert_inertia()
        .satisfies("q", |q: String| q.chars().count() == 99);
    Ok(())
}

#[laravel::test]
async fn story_2_1_results_come_20_to_a_page(app: Application) -> laravel::Result<()> {
    let user = person().await?;
    for number in 10..31 {
        approved(&format!("Windmill {number}")).await?;
    }

    assert_eq!(names(&app, &user, "/catalog?q=windmill").await.len(), 20);
    assert_eq!(names(&app, &user, "/catalog?q=windmill&page=2").await, ["Windmill 30"]);
    open(&app, &user, "/catalog?q=windmill&page=2")
        .await
        .assert_inertia()
        .equals("products.total", 21)
        .equals("products.current_page", 2)
        .equals("products.last_page", 2);

    for page in ["3", "999999999999"] {
        open(&app, &user, &format!("/catalog?q=windmill&page={page}"))
            .await
            .assert_redirect_to("/catalog?q=windmill&page=2");
    }
    open(&app, &user, "/catalog?q=nothing&page=2")
        .await
        .assert_redirect_to("/catalog?q=nothing&page=1");
    Ok(())
}

#[laravel::test]
async fn story_2_1_bourbon_page_shows_every_known_field(app: Application) -> laravel::Result<()> {
    let product = create!(Product::factory().approved() {
        name: "Amber Mill",
        brand: "Copper Lantern",
        distillery_name: "Made-Up Hollow",
        styles: vec![Style::BottledInBond],
        proof: Decimal::from(100),
        age_years: 4_i16,
        corn_percent: 70_i16,
        rye_percent: 0_i16,
        wheat_percent: 20_i16,
        barley_percent: 10_i16,
        price_range: PriceRange::Three,
        availability: Availability::Limited,
        description: "Made up for the tests.",
    })
    .await?;
    create!(Image::factory() {
        product: &product,
        path: "products/amber.jpg",
        source_url: "https://photos.example/amber",
        license: "CC BY-SA 4.0",
        credit: "Robin Lens",
    })
    .await?;
    for name in ["The Mill", "AM Bonded"] {
        create!(ProductAlias::factory() { product: &product, name: name }).await?;
    }
    let batch = create!(Release::factory() {
        product: &product,
        kind: ReleaseKind::Pick,
        label: "Corner Shop",
        proof: decimal("100.50"),
        availability: Availability::Discontinued,
    })
    .await?;
    let year = create!(Release::factory() { product: &product, kind: ReleaseKind::Year, label: "2024" }).await?;

    open(&app, &person().await?, &format!("/catalog/{}", product.id))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Catalog/Show")
        .satisfies("product.photo_url", |url: String| {
            url.ends_with("/storage/products/amber.jpg")
        })
        // Lists every prop, so nothing private (who suggested it, admin notes) can slip in.
        .scope("product", |shown| {
            shown
                .has("photo_url")
                .equals("id", product.id)
                .equals("name", "Amber Mill")
                .equals("brand", "Copper Lantern")
                .equals("distillery", "Made-Up Hollow")
                .equals("styles", json!(["bottled_in_bond"]))
                .equals("proof", "100")
                .equals("age_years", 4)
                .equals("mashbill", json!({ "corn": 70, "rye": 0, "wheat": 20, "barley": 10 }))
                .equals("price_range", "$$$")
                .equals("availability", "limited")
                .equals("description", "Made up for the tests.")
                .equals("aliases", json!(["AM Bonded", "The Mill"]))
                .equals(
                    "releases",
                    json!([
                        { "id": year.id, "kind": "year", "label": "2024", "proof": null, "availability": null },
                        { "id": batch.id, "kind": "pick", "label": "Corner Shop", "proof": "100.5",
                          "availability": "discontinued" },
                    ]),
                )
                .equals(
                    "photo_credit",
                    json!({
                        "credit": "Robin Lens",
                        "source_url": "https://photos.example/amber",
                        "license": "CC BY-SA 4.0",
                        "license_url": "https://creativecommons.org/licenses/by-sa/4.0/",
                    }),
                )
                .equals("review", Value::Null)
                .equals("rejection_reason", Value::Null)
        });
    Ok(())
}

#[laravel::test]
async fn story_2_1_unknown_fields_stay_empty(app: Application) -> laravel::Result<()> {
    let product = create!(Product::factory().approved() {
        price_range: None::<PriceRange>,
        description: None::<String>,
    })
    .await?;

    let page = open(&app, &person().await?, &format!("/catalog/{}", product.id)).await;
    let page = page.assert_ok().assert_inertia();
    for field in [
        "age_years",
        "mashbill",
        "price_range",
        "description",
        "photo_url",
        "photo_credit",
    ] {
        page.equals(&format!("product.{field}"), Value::Null);
    }
    page.has_count("product.releases", 0).has_count("product.aliases", 0);
    Ok(())
}

#[laravel::test]
async fn sec_unapproved_bourbons_are_only_for_their_sender(app: Application) -> laravel::Result<()> {
    let sender = person().await?;
    let other = person().await?;
    let mut product = create!(Product::factory() { name: "Hidden Hollow" }).await?;
    let path = format!("/catalog/{}", product.id);
    open(&app, &sender, &path).await.assert_not_found();

    create!(Submission::factory() {
        product: &product,
        submitter: &sender,
        rejection_reason: "It's a rye, not a bourbon.",
    })
    .await?;
    open(&app, &sender, &path)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("product.review", "pending")
        .equals("product.availability", Value::Null)
        .equals("product.rejection_reason", Value::Null);
    open(&app, &other, &path).await.assert_not_found();
    open(&app, &sender, "/catalog?q=hidden")
        .await
        .assert_inertia()
        .equals("products.data.0.review", "pending");

    update!(product {
        status: ProductStatus::Rejected
    })
    .await?;
    open(&app, &sender, &path)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("product.review", "rejected")
        .equals("product.rejection_reason", "It's a rye, not a bourbon.");
    open(&app, &other, &path).await.assert_not_found();
    assert_eq!(names(&app, &other, "/catalog").await, [""; 0]);

    update!(product {
        status: ProductStatus::Approved,
        availability: Availability::Wide
    })
    .await?;
    open(&app, &other, &path)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("product.review", Value::Null)
        .equals("product.rejection_reason", Value::Null);
    Ok(())
}

#[laravel::test]
async fn story_2_1_a_merged_bourbon_leads_to_the_one_kept(app: Application) -> laravel::Result<()> {
    let user = person().await?;
    let kept = approved("Old Windmill").await?;
    let middle = merged_into(&kept).await?;
    let first = merged_into(&middle).await?;

    for merged in [&middle, &first] {
        open(&app, &user, &format!("/catalog/{}", merged.id))
            .await
            .assert_redirect_to(format!("/catalog/{}", kept.id))
            .assert_session_has("status", "That one was a duplicate. This is the one we kept.");
    }
    // After a change on the old page, what came of it isn't lost on the way.
    app.get(format!("/catalog/{}", first.id))
        .acting_as(&user)
        .with_session(json!({ "status": "Tasting removed." }))
        .await
        .assert_session_has(
            "status",
            "Tasting removed. That one was a duplicate. This is the one we kept.",
        );
    assert_eq!(names(&app, &user, "/catalog").await, ["Old Windmill"]);
    Ok(())
}

#[laravel::test]
async fn sec_a_merge_never_reveals_a_hidden_bourbon(app: Application) -> laravel::Result<()> {
    let user = person().await?;
    let into_a_draft = merged_into(&Product::factory().create().await?).await?;
    let mut one = Product::factory().create().await?;
    let circular = merged_into(&one).await?;
    update!(one {
        status: ProductStatus::Merged,
        merged_into: &circular
    })
    .await?;

    for id in [
        into_a_draft.id.to_string(),
        one.id.to_string(),
        "0".to_owned(),
        "-1".to_owned(),
        "999999".to_owned(),
        i64::MAX.to_string(),
        u64::MAX.to_string(),
        "windmill".to_owned(),
    ] {
        open(&app, &user, &format!("/catalog/{id}")).await.assert_not_found();
    }
    Ok(())
}

#[laravel::test]
async fn story_2_1_the_catalog_knows_what_they_came_to_add(app: Application) -> laravel::Result<()> {
    let user = person().await?;
    for (path, add) in [
        ("/catalog", Value::Null),
        ("/catalog?add=owned", json!("owned")),
        ("/catalog?q=mill&add=wishlist", json!("wishlist")),
    ] {
        open(&app, &user, path)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("add", add);
    }
    Ok(())
}

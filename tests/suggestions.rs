mod common;

use app::http::middleware::SHOWN_PERSON;
use app::models::{Product, ProductStatus, Submission, User};
use common::{PASSWORD, stored, suggest, suggested_by, user_with_password};
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

const FORM: &str = "/suggestions/create";

async fn person() -> laravel::Result<User> {
    User::factory().create().await
}

async fn all() -> laravel::Result<Vec<Product>> {
    Product::query()
        .with(Product::submission)
        .order_by(Product::id)
        .get()
        .await
}

async fn approved(name: &str, brand: &str) -> laravel::Result<Product> {
    create!(Product::factory().approved() { name: name, brand: brand }).await
}

#[laravel::test]
async fn sec_suggesting_needs_a_login(app: Application) -> laravel::Result<()> {
    app.get(FORM).await.assert_redirect_to("/login");
    app.post("/suggestions").await.assert_redirect_to("/login");
    app.assert_database_count("products", 0).await;
    Ok(())
}

#[laravel::test]
async fn sec_a_suggestion_from_another_site_is_refused(app: Application) -> laravel::Result<()> {
    let person = person().await?;
    app.post("/suggestions")
        .form(json!({ "name": "Zinc Heron", "brand": "Zinc", "distillery_name": "Zinc", "proof": "90" }))
        .acting_as(&person)
        .header(SHOWN_PERSON, person.id.to_string())
        .header("sec-fetch-site", "cross-site")
        .await
        .assert_forbidden();
    app.assert_database_count("products", 0).await;
    Ok(())
}

#[laravel::test]
async fn story_2_5_form_starts_with_the_text_searched_for(app: Application) -> laravel::Result<()> {
    let person = person().await?;
    for (path, name) in [
        (FORM.to_owned(), String::new()),
        (format!("{FORM}?name=Zinc+Heron"), "Zinc Heron".to_owned()),
        (format!("{FORM}?name=Zinc%00Heron"), "Zinc Heron".to_owned()),
        (format!("{FORM}?name={}", "a".repeat(101)), "a".repeat(100)),
    ] {
        app.get(&path)
            .acting_as(&person)
            .await
            .assert_ok()
            .assert_inertia()
            .component("Suggestions/Create")
            .equals("name", name);
    }
    Ok(())
}

#[laravel::test]
async fn story_2_5_sending_saves_a_draft_and_what_was_typed(app: Application) -> laravel::Result<()> {
    let person = person().await?;
    let sent = suggest(&app, &person, json!({ "name": "  Zinc Heron ", "age_years": "6" })).await;

    let products = all().await?;
    let [product] = &products[..] else {
        panic!("expected one bourbon, found {}", products.len());
    };
    sent.assert_redirect_to(format!("/catalog/{}", product.id))
        .assert_session_has("status", "“Zinc Heron” is sent for review.");
    assert_eq!(product.name, "Zinc Heron");
    assert_eq!(product.brand, "Zinc Heron");
    assert_eq!(product.distillery_name, "Made-Up Hollow");
    assert_eq!(product.proof.normalized().to_string(), "95.5");
    assert_eq!(product.age_years, Some(6));
    assert_eq!(product.status, ProductStatus::Draft);
    let submission = product.submission.as_ref().unwrap();
    assert_eq!(submission.submitter_id, Some(person.id));
    assert_eq!(submission.draft_file, None);
    assert_eq!(
        submission.proposed,
        json!({
            "name": "Zinc Heron",
            "brand": "Zinc Heron",
            "distillery": "Made-Up Hollow",
            "proof": "95.5",
            "age": 6,
        })
    );
    Ok(())
}

#[laravel::test]
async fn story_2_5_an_empty_age_means_no_age_statement(app: Application) -> laravel::Result<()> {
    suggest(&app, &person().await?, json!({})).await;

    let products = all().await?;
    assert_eq!(products[0].age_years, None);
    assert_eq!(
        products[0].submission.as_ref().unwrap().proposed["age"],
        "no age statement"
    );
    Ok(())
}

#[laravel::test]
async fn story_2_5_pending_404_for_others(app: Application) -> laravel::Result<()> {
    let (sender, other) = (person().await?, person().await?);
    suggest(&app, &sender, json!({})).await;
    let path = format!("/catalog/{}", all().await?[0].id);
    let search = "/catalog?q=zinc+heron";

    app.get(&path)
        .acting_as(&sender)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("product.review", "pending");
    app.get(search)
        .acting_as(&sender)
        .await
        .assert_inertia()
        .equals("products.total", 1);

    app.get(&path).acting_as(&other).await.assert_not_found();
    app.get(search)
        .acting_as(&other)
        .await
        .assert_inertia()
        .equals("products.total", 0);
    Ok(())
}

#[laravel::test]
async fn story_2_5_mistakes_are_shown_next_to_the_field(app: Application) -> laravel::Result<()> {
    let person = person().await?;
    let proof = "Enter the proof, from 80 to 200, with at most 2 decimals.";
    for (changes, field, message) in [
        (json!({ "name": " " }), "name", "Enter the name."),
        (json!({ "name": "?!" }), "name", "Use at least one letter or number."),
        (
            json!({ "name": "a".repeat(256) }),
            "name",
            "Use 255 characters or fewer.",
        ),
        (json!({ "brand": "" }), "brand", "Enter the brand."),
        (
            json!({ "distillery_name": "" }),
            "distillery_name",
            "Enter the distillery.",
        ),
        (json!({ "proof": "" }), "proof", proof),
        (json!({ "proof": "200.01" }), "proof", proof),
        (
            json!({ "proof": "79.99" }),
            "proof",
            "Bourbon is bottled at 80 proof or higher.",
        ),
        (
            json!({ "age_years": "51" }),
            "age_years",
            "Enter whole years from 1 to 50, or leave it empty.",
        ),
    ] {
        suggest(&app, &person, changes)
            .await
            .assert_redirect_to(FORM)
            .assert_invalid(&[field])
            .assert_invalid_messages(&[(field, message)]);
    }
    app.assert_database_count("products", 0).await;
    app.assert_database_count("submissions", 0).await;

    suggest(&app, &person, json!({ "proof": "80" })).await.assert_valid(&[]);
    app.assert_database_count("products", 1).await;
    Ok(())
}

#[laravel::test]
async fn sec_a_suggestion_sets_only_its_own_fields(app: Application) -> laravel::Result<()> {
    let (sender, other) = (person().await?, person().await?);
    let existing = approved("Old Windmill", "Copper Lantern").await?;

    suggest(
        &app,
        &sender,
        json!({
            "id": existing.id,
            "status": "approved",
            "availability": "allocated",
            "styles": ["wheated"],
            "price_range": "$$$",
            "description": "Buy it here.",
            "aliases": "Old Windmill",
            "releases": [{ "kind": "year", "label": "2024" }],
            "merged_into_id": existing.id,
            "submitter_id": other.id,
            "draft_file": "zinc.json",
            "sources": ["https://made-up.example"],
            "proposed": { "name": "Other" },
            "rejection_reason": "None",
        }),
    )
    .await;

    let saved = stored(&all().await?[1]).await?;
    assert_ne!(saved.id, existing.id);
    assert_eq!((saved.status, saved.merged_into_id), (ProductStatus::Draft, None));
    assert_eq!((saved.availability, saved.price_range), (None, None));
    assert!(saved.styles.is_empty() && saved.aliases.is_empty() && saved.releases.is_empty());
    assert_eq!(saved.description, None);
    let submission = saved.submission.as_ref().unwrap();
    assert_eq!(submission.submitter_id, Some(sender.id));
    assert_eq!((&submission.draft_file, &submission.rejection_reason), (&None, &None));
    assert!(submission.sources.is_empty());
    assert_eq!(submission.proposed["name"], "Zinc Heron");
    assert_eq!(submission.proposed.as_object().unwrap().len(), 5);
    Ok(())
}

async fn delete_account(app: &Application, email: &str) -> TestResponse {
    let login = common::log_in(app, email, PASSWORD).await;
    app.post("/profile/delete")
        .with_cookies_from(&login)
        .form([("shown_email", email), ("password", PASSWORD)])
        .await
}

#[laravel::test]
async fn story_0_3_keeps_approved_submissions(app: Application) -> laravel::Result<()> {
    let person = user_with_password("sam@example.test").await?;
    let product = approved("Zinc Heron", "Zinc Heron").await?;
    suggested_by(&person, &product).await?;

    delete_account(&app, "sam@example.test")
        .await
        .assert_redirect_to("/login");

    let kept = stored(&product).await?;
    assert_eq!(kept.status, ProductStatus::Approved);
    assert_eq!(kept.submission.as_ref().unwrap().submitter_id, None);
    app.get(format!("/catalog/{}", product.id))
        .acting_as(&User::factory().create().await?)
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test]
async fn story_0_3_a_waiting_suggestion_stays_without_a_name(app: Application) -> laravel::Result<()> {
    let person = user_with_password("sam@example.test").await?;
    suggest(&app, &person, json!({})).await;

    delete_account(&app, "sam@example.test")
        .await
        .assert_redirect_to("/login");

    let kept = Submission::query().with(Submission::product).first_or_fail().await?;
    assert_eq!(kept.submitter_id, None);
    assert_eq!(kept.product.status, ProductStatus::Draft);
    let admin = common::admin().await?;
    app.get("/admin/catalog")
        .acting_as(&admin)
        .await
        .assert_dont_see("Sam Porter")
        .assert_inertia()
        .equals("entries.data.0.name", "Zinc Heron")
        .equals("entries.data.0.origin", json!({ "kind": "deleted_account" }));
    Ok(())
}

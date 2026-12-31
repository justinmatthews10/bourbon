mod common;

use app::models::{Bottle, BottleStatus, FlavorTag, Product, Release, ReleaseKind, ShelfState, Tasting, User};
use app::stash::shelf;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use serde_json::{Value, json};

use common::{person_and_bourbon, put_on_shelf};

const FILES: [&str; 4] = ["bourbon.json", "stash.csv", "bottles.csv", "ratings.csv"];

async fn download(app: &Application, person: &User, file: &str) -> String {
    let response = app.get(format!("/profile/export/{file}")).acting_as(person).await;
    response.assert_ok();
    assert_eq!(response.header("cache-control"), Some("no-store"));
    let disposition = response.header("content-disposition").unwrap_or_default();
    assert!(
        disposition.starts_with("attachment") && disposition.contains(file),
        "{disposition}"
    );
    response.text()
}

async fn json_of(app: &Application, person: &User) -> laravel::Result<Value> {
    Ok(serde_json::from_str(&download(app, person, "bourbon.json").await)?)
}

/// A finished bottle, a sealed one, and one rating with everything filled in.
async fn collection() -> laravel::Result<(User, Product)> {
    let (person, product) = person_and_bourbon().await?;
    put_on_shelf(&person, &product, Some(ShelfState::Owned)).await?;
    let batch =
        create!(Release::factory() { product: &product, kind: ReleaseKind::Batch, label: "Batch 7", proof: Decimal::from(101) })
            .await?;
    create!(Bottle::factory() {
        user: &person,
        product: &product,
        release: &batch,
        status: BottleStatus::Finished,
        price: "45.50".parse::<Decimal>()?,
        store: "=Corner, \"Spirits\"",
        purchase_date: date(2026, 1, 2),
        opened_on: date(2026, 2, 3),
        finished_on: date(2026, 3, 4),
    })
    .await?;
    let rating = create!(Tasting::factory() {
        user: &person,
        product: &product,
        tasted_on: date(2026, 2, 3),
        stars: "4.5".parse::<Decimal>()?,
        nose: "Toffee",
    })
    .await?;
    let tag = FlavorTag::query()
        .filter(FlavorTag::name.eq("Caramel"))
        .first_or_fail()
        .await?;
    rating.flavor_tags().attach(tag.id).await?;
    Ok((person, product))
}

#[laravel::test]
async fn story_6_1_includes_bottle_status_dates(app: Application) -> laravel::Result<()> {
    let (person, product) = collection().await?;

    let export = json_of(&app, &person).await?;

    let bourbon = &export["bourbons"][0];
    assert_eq!(bourbon["id"], product.id);
    assert_eq!(bourbon["shelf"], "owned");
    assert_eq!(bourbon["bottles"][0]["status"], "sealed");
    assert_eq!(
        bourbon["bottles"][1],
        json!({
            "status": "finished", "release": { "kind": "batch", "label": "Batch 7", "proof": 101.0 },
            "price": 45.5, "store": "=Corner, \"Spirits\"", "purchased_on": "2026-01-02", "size_ml": 750,
            "opened_on": "2026-02-03", "finished_on": "2026-03-04",
            "stopper_letter": null, "own_value": null,
        })
    );
    assert_eq!(
        bourbon["ratings"],
        json!([{
            "tasted_on": "2026-02-03", "stars": 4.5, "release": null, "nose": "Toffee", "palate": null,
            "finish": null, "flavors": ["Caramel"],
        }])
    );
    Ok(())
}

#[laravel::test]
async fn story_6_1_spreadsheet_files(app: Application) -> laravel::Result<()> {
    let (person, _) = collection().await?;

    let stash = download(&app, &person, "stash.csv").await;
    assert!(stash.starts_with("\u{feff}Bourbon,Brand,"));
    assert!(
        stash.contains("\r\nZinc Heron,")
            && stash.contains(&format!(",owned,{},1,4.5\r\n", laravel::now().strftime("%Y-%m-%d"))),
        "{stash}"
    );

    let bottles = download(&app, &person, "bottles.csv").await;
    let finished = ",Batch 7,finished,45.5,\"'=Corner, \"\"Spirits\"\"\",2026-01-02,750,2026-02-03,2026-03-04,,\r\n";
    assert!(bottles.contains(finished), "{bottles}");
    assert!(bottles.contains(",,sealed,,,,750,,,,\r\n"), "{bottles}");

    let ratings = download(&app, &person, "ratings.csv").await;
    assert!(ratings.ends_with(",,2026-02-03,4.5,Toffee,,,Caramel\r\n"), "{ratings}");
    Ok(())
}

#[laravel::test]
async fn story_6_1_wishlist_and_ratings_without_a_shelf_are_included(app: Application) -> laravel::Result<()> {
    let (person, wished) = person_and_bourbon().await?;
    put_on_shelf(&person, &wished, Some(ShelfState::Wishlist)).await?;
    let rated = create!(Product::factory().approved() { name: "Amber Moth" }).await?;
    create!(Tasting::factory() { user: &person, product: &rated }).await?;
    assert!(shelf::entry(&person, rated.id).await?.is_none());

    let export = json_of(&app, &person).await?;

    let shelves: Vec<_> = export["bourbons"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|bourbon| (bourbon["name"].clone(), bourbon["shelf"].clone()))
        .collect();
    assert_eq!(
        shelves,
        [
            (json!("Amber Moth"), json!(null)),
            (json!("Zinc Heron"), json!("wishlist"))
        ]
    );
    let stash = download(&app, &person, "stash.csv").await;
    assert!(!stash.contains("Amber Moth"));
    Ok(())
}

#[laravel::test]
async fn story_6_1_nothing_yet_is_still_a_file(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;

    assert_eq!(json_of(&app, &person).await?["bourbons"], json!([]));
    for file in &FILES[1..] {
        assert_eq!(download(&app, &person, file).await.lines().count(), 1);
    }
    Ok(())
}

#[laravel::test]
async fn ownership_export_holds_nobody_elses_data(app: Application) -> laravel::Result<()> {
    let (_, product) = collection().await?;
    let other = User::factory().create().await?;
    put_on_shelf(&other, &product, Some(ShelfState::Wishlist)).await?;

    let export = json_of(&app, &other).await?;
    assert_eq!(export["bourbons"][0]["shelf"], "wishlist");
    assert_eq!(export["bourbons"][0]["bottles"], json!([]));
    assert_eq!(export["bourbons"][0]["ratings"], json!([]));
    for file in FILES {
        let text = download(&app, &other, file).await;
        assert!(!text.contains("Corner") && !text.contains("Toffee"), "{file}");
    }
    Ok(())
}

#[laravel::test]
async fn sec_export_leaves_out_who_it_is(app: Application) -> laravel::Result<()> {
    let (person, _) = collection().await?;

    let text = download(&app, &person, "bourbon.json").await;

    assert!(!text.contains(&person.email) && !text.contains(&person.name) && !text.contains("1985"));
    Ok(())
}

#[laravel::test]
async fn sec_export_needs_a_login_and_a_known_file(app: Application) -> laravel::Result<()> {
    for file in FILES {
        app.get(format!("/profile/export/{file}"))
            .await
            .assert_redirect_to("/profile");
    }
    let person = User::factory().create().await?;
    app.get("/profile/export/users.csv")
        .acting_as(&person)
        .await
        .assert_not_found();
    Ok(())
}

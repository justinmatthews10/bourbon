//! What a whiskey costs in a store: an admin's own, and the list `catalog:prices` loads (story 7.13).

mod common;

use app::catalog::merge::merge;
use app::models::{Product, User};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::testing::TestCommandResult;
use laravel::testing::prelude::*;
use laravel::time::civil::{Date, date};
use serde_json::{Value, json};

use common::{admin, bourbon, review_form, stored, submit};

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/catalog-drafts");
const HEAD: &str = "draft,approx_store_price,size_ml\n";
const LANTERN: &str = "Copper Lantern Bonded";
const CREEK: &str = "Quiet Creek Wheated";

async fn load(app: &Application, day: &str, list: &str) -> TestCommandResult {
    let name = format!("bourbon-prices-{}-{}.csv", std::process::id(), laravel::str::random(12));
    let path = std::env::temp_dir().join(name);
    std::fs::write(&path, list).unwrap();
    let command = app.command_args(["catalog:prices", day, path.to_str().unwrap()]).await;
    std::fs::remove_file(path).unwrap();
    command
}

/// Copper Lantern and Quiet Creek are approved. Old Windmill still waits for review.
async fn catalog(app: &Application) -> laravel::Result<()> {
    app.command_args(["catalog:import", FIXTURES]).await.assert_successful();
    let form = json!({ "copper-lantern-bonded.json": "wide", "quiet-creek-wheated.json": "wide" });
    let path = std::env::temp_dir().join(format!("bourbon-approved-{}.json", laravel::str::random(12)));
    std::fs::write(&path, form.to_string())?;
    let approved = app.command_args(["catalog:approve", path.to_str().unwrap()]).await;
    std::fs::remove_file(path)?;
    approved.assert_successful();
    app.travel(1.minutes());
    Ok(())
}

async fn named(name: &str) -> laravel::Result<Product> {
    Product::query().filter(Product::name.eq(name)).first_or_fail().await
}

async fn price_of(name: &str) -> laravel::Result<Option<(String, Option<Date>)>> {
    let product = named(name).await?;
    Ok(product
        .store_price
        .map(|price| (price.to_string(), product.store_price_on)))
}

fn price(amount: &str, on: Date) -> Option<(String, Option<Date>)> {
    Some((amount.to_owned(), Some(on)))
}

/// Saves the review form of an entry with `changes`.
async fn save(app: &Application, person: &User, product: &Product, changes: Value) -> laravel::Result<()> {
    let mut form = review_form(product, json!({ "name": product.name, "brand": product.brand })).await?;
    for (field, value) in changes.as_object().into_iter().flatten() {
        form[field] = value.clone();
    }
    submit(app, person, "PUT", &format!("/admin/catalog/{}", product.id), &form)
        .await
        .assert_session_has("status", "Your changes are saved.");
    Ok(())
}

#[laravel::test]
async fn story_7_13_loads_the_list_and_twice_changes_nothing(app: Application) -> laravel::Result<()> {
    catalog(&app).await?;
    let list = format!("{HEAD}copper-lantern-bonded,45,750\nquiet-creek-wheated,80,700\n");
    load(&app, "2026-12-01", &list)
        .await
        .assert_successful()
        .assert_output_contains("Loaded 2. Already up to date: 0. Skipped: 0. Not found: 0.");
    let day = date(2026, 12, 1);
    assert_eq!(price_of(LANTERN).await?, price("45.00", day));
    // 80 x 750 / 700 = 85.714
    assert_eq!(price_of(CREEK).await?, price("85.71", day));

    let version = named(LANTERN).await?.updated_at;
    app.travel(1.minutes());
    load(&app, "2026-12-01", &list)
        .await
        .assert_successful()
        .assert_output_contains("Loaded 0. Already up to date: 2. Skipped: 0. Not found: 0.");
    assert_eq!(named(LANTERN).await?.updated_at, version);

    // Only another price, and then only another day.
    let list = format!("{HEAD}copper-lantern-bonded,47.5,750\n");
    for (day, on) in [("2026-12-01", day), ("2027-02-01", date(2027, 2, 1))] {
        load(&app, day, &list)
            .await
            .assert_output_contains("Loaded 1. Already up to date: 0. Skipped: 0. Not found: 0.");
        assert_eq!(price_of(LANTERN).await?, price("47.50", on));
    }
    assert_eq!(price_of(CREEK).await?, price("85.71", day));
    Ok(())
}

#[laravel::test]
async fn story_7_13_the_list_leaves_an_admins_price_alone(app: Application) -> laravel::Result<()> {
    catalog(&app).await?;
    let list = format!("{HEAD}copper-lantern-bonded,45,750\nquiet-creek-wheated,60,750\n");
    load(&app, "2026-12-01", &list).await.assert_successful();
    app.travel(1.minutes());
    let admin = admin().await?;
    save(&app, &admin, &named(LANTERN).await?, json!({ "store_price": "52" })).await?;
    save(&app, &admin, &named(CREEK).await?, json!({ "store_price": "" })).await?;

    load(&app, "2027-02-01", &list)
        .await
        .assert_successful()
        .assert_error_output_contains("copper-lantern-bonded: An admin set its price.")
        .assert_output_contains("Loaded 0. Already up to date: 0. Skipped: 2. Not found: 0.");
    assert_eq!(price_of(LANTERN).await?, price("52.00", laravel::time::today()));
    assert_eq!(price_of(CREEK).await?, None);
    Ok(())
}

/// Changing something else about it doesn't make the price the admin's.
#[laravel::test]
async fn story_7_13_saving_the_same_price_keeps_its_date(app: Application) -> laravel::Result<()> {
    catalog(&app).await?;
    let list = |price: u8| format!("{HEAD}copper-lantern-bonded,{price},750\n");
    load(&app, "2026-12-01", &list(45)).await.assert_successful();
    app.travel(1.minutes());
    let changes = json!({ "store_price": "45", "description": "Made up." });
    save(&app, &admin().await?, &named(LANTERN).await?, changes).await?;
    assert_eq!(price_of(LANTERN).await?, price("45.00", date(2026, 12, 1)));

    load(&app, "2027-02-01", &list(46))
        .await
        .assert_output_contains("Loaded 1. Already up to date: 0. Skipped: 0. Not found: 0.");
    Ok(())
}

#[laravel::test]
async fn story_7_13_reports_what_it_skips_and_cannot_find(app: Application) -> laravel::Result<()> {
    catalog(&app).await?;
    let list = format!("{HEAD}copper-lantern-bonded,45,750\nold-windmill-barrel-proof,70,750\nnever-imported,30,750\n");
    load(&app, "2026-12-01", &list)
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("old-windmill-barrel-proof: It isn't approved.")
        .assert_error_output_contains("never-imported: No whiskey came from this draft.")
        .assert_output_contains("Loaded 1. Already up to date: 0. Skipped: 1. Not found: 1.");
    let waiting = Product::query().filter(Product::name.ne(LANTERN)).get().await?;
    assert!(waiting.iter().all(|product| product.store_price.is_none()));
    Ok(())
}

/// A row about a merged whiskey is for the one that was kept, unless that one has a row of its own.
#[laravel::test]
async fn story_7_13_the_list_follows_merges(app: Application) -> laravel::Result<()> {
    catalog(&app).await?;
    let merge_into = async |from: &Product, kept: &Product| {
        merge((from.id, Some(from.updated_at)), (kept.id, Some(kept.updated_at))).await
    };
    let other = bourbon("Zinc Heron").await?;
    merge_into(&named(CREEK).await?, &other).await?;
    let list = format!("{HEAD}quiet-creek-wheated,60,750\n");
    load(&app, "2026-12-01", &list).await.assert_successful();
    assert_eq!(price_of("Zinc Heron").await?, price("60.00", date(2026, 12, 1)));
    assert_eq!(price_of(CREEK).await?, None);

    merge_into(&stored(&other).await?, &named(LANTERN).await?).await?;
    assert_eq!(price_of(LANTERN).await?, price("60.00", date(2026, 12, 1)));
    for list in [
        format!("{HEAD}copper-lantern-bonded,45,750\nquiet-creek-wheated,61,750\n"),
        format!("{HEAD}quiet-creek-wheated,61,750\ncopper-lantern-bonded,45,750\n"),
    ] {
        load(&app, "2027-02-01", &list)
            .await
            .assert_successful()
            .assert_error_output_contains("quiet-creek-wheated: It was merged into a whiskey that has a row already.");
        assert_eq!(price_of(LANTERN).await?, price("45.00", date(2027, 2, 1)));
    }
    Ok(())
}

#[laravel::test]
async fn story_7_13_a_list_with_a_mistake_changes_nothing(app: Application) -> laravel::Result<()> {
    catalog(&app).await?;
    let good = "copper-lantern-bonded,45,750\n";
    for (list, problem) in [
        (format!("{HEAD}{good}quiet-creek-wheated,0,750\n"), "Line 3:"),
        (format!("{HEAD}{good}quiet-creek-wheated,-5,750\n"), "Line 3:"),
        (format!("{HEAD}{good}quiet-creek-wheated,1000000,750\n"), "Line 3:"),
        (format!("{HEAD}{good}quiet-creek-wheated,60,0\n"), "Line 3:"),
        (format!("{HEAD}{good}quiet-creek-wheated,60\n"), "Line 3:"),
        (format!("{HEAD}{good}quiet-creek-wheated,60,750,x\n"), "Line 3:"),
        (format!("{HEAD}{good}{good}"), "Line 3:"),
        (good.to_owned(), "The first line has to be"),
    ] {
        load(&app, "2026-12-01", &list)
            .await
            .assert_exit_code(1)
            .assert_error_output_contains(problem);
        assert_eq!(price_of(LANTERN).await?, None, "{list}");
    }
    app.command_args(["catalog:prices", "2026-12-01", "no-such-list.csv"])
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("Can't read the list no-such-list.csv");
    Ok(())
}

/// Of two rows about one whiskey the first counts, so loading twice still changes nothing.
#[laravel::test]
async fn story_7_13_two_merged_rows_set_one_price(app: Application) -> laravel::Result<()> {
    catalog(&app).await?;
    let mut kept = bourbon("Zinc Heron").await?;
    for name in [LANTERN, CREEK] {
        let from = named(name).await?;
        merge((from.id, Some(from.updated_at)), (kept.id, Some(kept.updated_at))).await?;
        kept = stored(&kept).await?;
    }
    let list = format!("{HEAD}quiet-creek-wheated,60,750\ncopper-lantern-bonded,45,750\n");
    for summary in ["Loaded 1. Already up to date: 0.", "Loaded 0. Already up to date: 1."] {
        load(&app, "2026-12-01", &list)
            .await
            .assert_successful()
            .assert_output_contains(&format!("{summary} Skipped: 1. Not found: 0."));
        assert_eq!(price_of("Zinc Heron").await?, price("45.00", date(2026, 12, 1)));
    }
    Ok(())
}

/// Whichever of the two an admin emptied, the list doesn't fill it in again.
#[laravel::test]
async fn story_7_13_a_merge_keeps_what_an_admin_decided(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    catalog(&app).await?;
    let list = format!("{HEAD}copper-lantern-bonded,45,750\nquiet-creek-wheated,60,750\n");
    load(&app, "2026-12-01", &list).await.assert_successful();
    app.travel(1.minutes());
    for (name, emptied_is_kept) in [(LANTERN, true), (CREEK, false)] {
        save(&app, &admin, &named(name).await?, json!({ "store_price": "" })).await?;
        let (emptied, other) = (named(name).await?, bourbon(&format!("Zinc Heron {name}")).await?);
        let (from, kept) = if emptied_is_kept {
            (other, emptied)
        } else {
            (emptied, other)
        };
        merge((from.id, Some(from.updated_at)), (kept.id, Some(kept.updated_at))).await?;
        load(&app, "2027-02-01", &list).await.assert_successful();
        assert_eq!(stored(&kept).await?.store_price, None, "{name}");
    }
    Ok(())
}

#[laravel::test]
async fn story_7_13_an_admins_open_page_cannot_undo_a_load(app: Application) -> laravel::Result<()> {
    catalog(&app).await?;
    let product = named(LANTERN).await?;
    let form = review_form(&product, json!({ "name": product.name, "brand": product.brand })).await?;
    app.travel(1.minutes());
    let list = format!("{HEAD}copper-lantern-bonded,45,750\n");
    load(&app, "2026-12-01", &list).await.assert_successful();
    let path = format!("/admin/catalog/{}", product.id);
    submit(&app, &admin().await?, "PUT", &path, &form)
        .await
        .assert_session_has(
            "status",
            "This entry changed after you opened it, so nothing was saved. This is how it looks now.",
        );
    assert_eq!(price_of(LANTERN).await?, price("45.00", date(2026, 12, 1)));
    Ok(())
}

/// The real list, on the real catalog.
#[laravel::test]
async fn story_7_13_every_real_price_finds_its_whiskey(app: Application) -> laravel::Result<()> {
    app.command("catalog:import").await.assert_successful();
    app.command("catalog:approve").await.assert_successful();
    app.command("catalog:prices 2026-12-01")
        .await
        .assert_successful()
        .assert_output_contains("Loaded 1726. Already up to date: 0. Skipped: 0. Not found: 0.");
    let day = date(2026, 12, 1);
    assert_eq!(price_of("Buffalo Trace").await?, price("27.00", day));
    assert_eq!(price_of("Green Spot").await?, price("85.71", day));
    Ok(())
}

#[laravel::test]
async fn story_7_13_an_admin_sets_a_store_price(app: Application) -> laravel::Result<()> {
    let (admin, product) = (admin().await?, bourbon("Zinc Heron").await?);
    save(&app, &admin, &product, json!({ "store_price": "$1,045.50" })).await?;
    assert_eq!(price_of("Zinc Heron").await?, price("1045.50", laravel::time::today()));
    app.get(format!("/admin/catalog/{}", product.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("entry.store_price", "1045.50")
        .equals("entry.store_price_on", laravel::time::today().to_string());

    let path = format!("/admin/catalog/{}", product.id);
    for wrong in ["0", "-1", "1000000", "45.505", "a lot"] {
        let changes = json!({ "name": product.name, "brand": product.brand, "store_price": wrong });
        let form = review_form(&product, changes).await?;
        submit(&app, &admin, "PUT", &path, &form)
            .await
            .assert_invalid_messages(&[(
                "store_price",
                "Enter an amount from 0.01 to 999,999.99, like 45.50, or leave it empty.",
            )]);
    }
    assert_eq!(price_of("Zinc Heron").await?, price("1045.50", laravel::time::today()));
    Ok(())
}

#[laravel::test]
async fn sec_7_13_only_admins_set_or_see_a_store_price(app: Application) -> laravel::Result<()> {
    let product = create!(Product::factory().approved() {
        name: "Zinc Heron",
        store_price: "2468.13".parse::<Decimal>()?
    })
    .await?;
    let person = User::factory().create().await?;
    let path = format!("/admin/catalog/{}", product.id);
    let changes = json!({ "name": product.name, "brand": product.brand, "store_price": "1" });
    let form = review_form(&product, changes).await?;
    submit(&app, &person, "PUT", &path, &form).await.assert_forbidden();
    app.get(&path).acting_as(&person).await.assert_forbidden();
    assert_eq!(stored(&product).await?.store_price, Some("2468.13".parse()?));

    for page in ["/catalog", "/catalog?q=zinc", &format!("/catalog/{}", product.id)] {
        let text = app.get(page).acting_as(&person).await.text();
        assert!(text.contains("Zinc Heron"), "{page}");
        assert!(!text.contains("2468") && !text.contains("store_price"), "{page}");
    }
    Ok(())
}

//! Sorting and filtering the catalog (story 2.11).

use app::models::{Availability, PriceRange, Product, ProductStatus, ShelfEntry, ShelfState, Style, Submission, User};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn person() -> laravel::Result<User> {
    User::factory().create().await
}

async fn whiskey(name: &str, styles: &[Style], proof: &str) -> laravel::Result<Product> {
    create!(Product::factory().approved() {
        name: name,
        brand: "Copper Lantern",
        distillery_name: "Made-Up Hollow",
        styles: styles.to_vec(),
        proof: proof.parse::<Decimal>().unwrap(),
    })
    .await
}

/// The names on the page, in order. Their number is also the total.
async fn names(app: &Application, user: &User, query: &str) -> Vec<String> {
    let mut names = Vec::new();
    app.get(format!("/catalog?{query}"))
        .acting_as(user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Catalog/Index")
        .satisfies("products", |products: Value| {
            names = products["data"]
                .as_array()
                .unwrap()
                .iter()
                .map(|product| product["name"].as_str().unwrap().to_owned())
                .collect();
            products["total"] == names.len()
        });
    names
}

#[laravel::test]
async fn story_2_11_each_whiskey_is_of_one_kind(app: Application) -> laravel::Result<()> {
    let user = person().await?;
    whiskey("Straight", &[Style::StraightBourbon, Style::Wheated], "90").await?;
    whiskey("Bonded", &[Style::BottledInBond], "100").await?;
    whiskey("Bonded Rye", &[Style::BottledInBond, Style::StraightRye], "100").await?;
    whiskey("Young Rye", &[Style::RyeWhiskey], "90").await?;
    whiskey("Hollow", &[Style::Tennessee], "90").await?;
    whiskey("Wheat", &[Style::WheatWhiskey], "90").await?;
    whiskey("Malt", &[Style::AmericanSingleMalt], "90").await?;
    whiskey("Blend", &[Style::AmericanWhiskey], "90").await?;
    whiskey("Glen", &[Style::ScotchSingleMalt], "90").await?;
    whiskey("Glen Blend", &[Style::ScotchBlended], "90").await?;
    whiskey("Isle", &[Style::Irish], "90").await?;
    whiskey("Maple", &[Style::Canadian], "90").await?;
    whiskey("Cedar", &[Style::Japanese], "90").await?;
    whiskey("Faraway", &[Style::WorldWhisky], "90").await?;

    for (kind, expected) in [
        ("bourbon", vec!["Bonded", "Straight"]),
        ("rye", vec!["Bonded Rye", "Young Rye"]),
        ("tennessee", vec!["Hollow"]),
        ("other_american", vec!["Blend", "Malt", "Wheat"]),
        ("scotch", vec!["Glen", "Glen Blend"]),
        ("irish", vec!["Isle"]),
        ("canadian", vec!["Maple"]),
        ("japanese", vec!["Cedar"]),
        ("elsewhere", vec!["Faraway"]),
    ] {
        assert_eq!(names(&app, &user, &format!("kind={kind}")).await, expected, "{kind}");
    }
    Ok(())
}

#[laravel::test]
async fn story_2_11_filters_work_alone_together_and_in_a_search(app: Application) -> laravel::Result<()> {
    let user = person().await?;
    for (name, styles, proof, rarity, price) in [
        (
            "Amber Mill",
            vec![Style::StraightBourbon, Style::Wheated],
            "90",
            Availability::Wide,
            PriceRange::One,
        ),
        (
            "Birch Mill",
            vec![Style::StraightBourbon, Style::Wheated],
            "90",
            Availability::Allocated,
            PriceRange::Four,
        ),
        (
            "Cedar Mill",
            vec![Style::StraightRye],
            "90",
            Availability::Allocated,
            PriceRange::Four,
        ),
        (
            "Dusk Creek",
            vec![Style::Bourbon, Style::Wheated],
            "121",
            Availability::Allocated,
            PriceRange::Four,
        ),
    ] {
        create!(Product::factory().approved() {
            name: name, styles: styles, proof: proof.parse::<Decimal>().unwrap(), availability: rarity, price_range: price,
        })
        .await?;
    }

    for (query, expected) in [
        ("style=wheated", vec!["Amber Mill", "Birch Mill", "Dusk Creek"]),
        ("rarity=allocated", vec!["Birch Mill", "Cedar Mill", "Dusk Creek"]),
        ("price=$", vec!["Amber Mill"]),
        ("price=%24%24%24%24", vec!["Birch Mill", "Cedar Mill", "Dusk Creek"]),
        ("style=wheated&rarity=allocated", vec!["Birch Mill", "Dusk Creek"]),
        (
            "kind=bourbon&style=wheated&rarity=allocated&price=$$$$&proof=90&on_shelf=no",
            vec!["Birch Mill"],
        ),
        ("q=mill&rarity=allocated", vec!["Birch Mill", "Cedar Mill"]),
        ("q=mill&proof=120", vec![]),
    ] {
        assert_eq!(names(&app, &user, query).await, expected, "{query}");
    }
    Ok(())
}

#[laravel::test]
async fn story_2_11_proof_ranges_start_at_their_first_number(app: Application) -> laravel::Result<()> {
    let user = person().await?;
    for proof in [
        "80", "89.99", "90", "99.99", "100", "109.99", "110", "119.99", "120", "145.2",
    ] {
        whiskey(&format!("P{proof:0>6}"), &[Style::Bourbon], proof).await?;
    }

    for (range, expected) in [
        ("under_90", ["P000080", "P089.99"]),
        ("90", ["P000090", "P099.99"]),
        ("100", ["P000100", "P109.99"]),
        ("110", ["P000110", "P119.99"]),
        ("120", ["P000120", "P0145.2"]),
    ] {
        assert_eq!(
            names(&app, &user, &format!("proof={range}&sort=proof")).await.len(),
            2,
            "{range}"
        );
        let mut found = names(&app, &user, &format!("proof={range}")).await;
        found.sort();
        let mut expected = expected.map(str::to_owned);
        expected.sort();
        assert_eq!(found, expected, "{range}");
    }
    Ok(())
}

#[laravel::test]
async fn story_2_11_on_my_shelf_goes_by_my_own_shelf(app: Application) -> laravel::Result<()> {
    let (user, other) = (person().await?, person().await?);
    for (name, state) in [
        ("Owned", ShelfState::Owned),
        ("Tasted", ShelfState::Tasted),
        ("Wished", ShelfState::Wishlist),
    ] {
        let product = whiskey(name, &[Style::Bourbon], "90").await?;
        create!(ShelfEntry::factory() { user: &user, product: &product, state: state }).await?;
    }
    let theirs = whiskey("Theirs", &[Style::Bourbon], "90").await?;
    create!(ShelfEntry::factory() { user: &other, product: &theirs, state: ShelfState::Owned }).await?;
    whiskey("Nobody's", &[Style::Bourbon], "90").await?;

    assert_eq!(names(&app, &user, "on_shelf=yes").await, ["Owned", "Tasted", "Wished"]);
    assert_eq!(names(&app, &user, "on_shelf=no").await, ["Nobody's", "Theirs"]);
    Ok(())
}

#[laravel::test]
async fn story_2_11_sorts_with_ties_by_name_and_unknowns_last(app: Application) -> laravel::Result<()> {
    let user = person().await?;
    for (name, proof, age, rarity, price) in [
        ("A Mill", "90", None, Availability::Everyday, None),
        (
            "B Mill",
            "110.5",
            Some(6_i16),
            Availability::Discontinued,
            Some(PriceRange::Four),
        ),
        ("C Mill", "90", Some(12), Availability::Limited, Some(PriceRange::One)),
        ("D Mill", "110.5", None, Availability::Wide, Some(PriceRange::Three)),
        (
            "E Mill",
            "101",
            Some(12),
            Availability::Allocated,
            Some(PriceRange::Two),
        ),
        ("F Mill", "120", Some(4), Availability::Limited, Some(PriceRange::One)),
    ] {
        create!(Product::factory().approved() {
            name: name,
            proof: proof.parse::<Decimal>().unwrap(),
            age_years: age,
            availability: rarity,
            price_range: price,
        })
        .await?;
    }

    for (sort, expected) in [
        ("name", "ABCDEF"),
        ("proof", "FBDEAC"),
        ("age", "CEBFAD"),
        ("rarity", "BECFDA"),
        ("price", "CFEDBA"),
    ] {
        for query in [format!("sort={sort}"), format!("q=mill&sort={sort}")] {
            let found: String = names(&app, &user, &query).await.iter().map(|name| &name[..1]).collect();
            assert_eq!(found, expected, "{query}");
        }
    }
    Ok(())
}

#[laravel::test]
async fn story_2_11_a_search_starts_with_the_best_match(app: Application) -> laravel::Result<()> {
    let user = person().await?;
    whiskey("A Very Old Windmill", &[Style::Bourbon], "120").await?;
    whiskey("Old Windmill", &[Style::Bourbon], "90").await?;

    assert_eq!(
        names(&app, &user, "q=old+windmill&kind=bourbon").await,
        ["Old Windmill", "A Very Old Windmill"]
    );
    assert_eq!(
        names(&app, &user, "q=old+windmill&sort=name").await,
        ["A Very Old Windmill", "Old Windmill"]
    );
    Ok(())
}

#[laravel::test]
async fn story_2_11_the_page_says_what_was_asked(app: Application) -> laravel::Result<()> {
    let user = person().await?;
    app.get("/catalog?rarity=limited&kind=rye&proof=100&on_shelf=no&sort=age")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("sort", "age")
        .equals(
            "filters",
            json!({ "kind": "rye", "style": null, "rarity": "limited", "price": null, "proof": "100", "on_shelf": "no" }),
        );
    // An old bookmark, or one typed by hand.
    app.get("/catalog?rarity=shiny&kind=&proof=95&price=free&on_shelf=maybe&style[]=wheated&sort=cost&q=x")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("q", "x")
        .equals("sort", Value::Null)
        .equals(
            "filters",
            json!({ "kind": null, "style": null, "rarity": null, "price": null, "proof": null, "on_shelf": null }),
        );
    Ok(())
}

#[laravel::test]
async fn story_2_11_a_page_past_the_end_keeps_everything_asked(app: Application) -> laravel::Result<()> {
    let user = person().await?;
    for number in 10..31 {
        whiskey(&format!("Windmill {number}"), &[Style::StraightRye], "101").await?;
    }

    app.get("/catalog?q=windmill&rate=true&add=owned&kind=rye&proof=100&sort=proof&page=9")
        .acting_as(&user)
        .await
        .assert_redirect_to("/catalog?q=windmill&rate=true&add=owned&kind=rye&proof=100&sort=proof&page=2");
    app.get("/catalog?kind=rye&page=2")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("products.total", 21)
        .equals("products.data.0.name", "Windmill 30");
    Ok(())
}

#[laravel::test]
async fn sec_2_11_no_filter_or_sort_shows_a_hidden_whiskey(app: Application) -> laravel::Result<()> {
    let (sender, other) = (person().await?, person().await?);
    for status in [ProductStatus::Draft, ProductStatus::Rejected] {
        let product =
            create!(Product::factory() { name: "Hidden Mill", styles: vec![Style::StraightRye], status: status })
                .await?;
        create!(Submission::factory() { product: &product, submitter: &sender }).await?;
    }
    // What a suggestion is stays open until an admin says so.
    let unknown =
        create!(Product::factory() { name: "Unknown Mill", styles: Vec::<Style>::new(), status: ProductStatus::Draft })
            .await?;
    create!(Submission::factory() { product: &unknown, submitter: &sender }).await?;

    for query in [
        "kind=rye",
        "kind=bourbon",
        "style=straight_rye",
        "price=$$",
        "proof=90",
        "on_shelf=no",
        "sort=name",
        "sort=rarity",
        "sort=proof",
        "sort=age",
        "sort=price",
        "q=mill&sort=rarity",
    ] {
        assert_eq!(names(&app, &other, query).await, [""; 0], "{query}");
    }
    assert_eq!(names(&app, &sender, "kind=rye").await, ["Hidden Mill", "Hidden Mill"]);
    assert_eq!(names(&app, &sender, "kind=bourbon").await, [""; 0]);
    assert_eq!(names(&app, &sender, "sort=rarity").await.len(), 3);
    Ok(())
}

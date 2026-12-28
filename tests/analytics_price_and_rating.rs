//! Rating against price paid on the stats page (story 7.3).

mod common;

use app::models::{Bottle, BottleStatus, Product, User};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::date;
use serde_json::{Value, json};

use common::analytics::{bought, fixture_person, rated, shown};
use common::bourbon;

/// A new whiskey with a bottle for each price and a tasting for each number of stars.
async fn whiskey(person: &User, name: &str, prices: &[&str], stars: &[&str]) -> laravel::Result<Product> {
    let product = bourbon(name).await?;
    add(person, &product, prices, stars).await?;
    Ok(product)
}

async fn add(person: &User, product: &Product, prices: &[&str], stars: &[&str]) -> laravel::Result<()> {
    for price in prices {
        bought(person, product, Some(price), None).await?;
    }
    for stars in stars {
        rated(person, product, stars, date(2026, 3, 8)).await?;
    }
    Ok(())
}

/// Enough others for a chart, all dear and poorly rated, so none of them is the best buy.
async fn four_dear_ones(person: &User) -> laravel::Result<()> {
    for (name, price) in [
        ("Dear One", "200"),
        ("Dear Two", "210"),
        ("Dear Three", "220"),
        ("Dear Four", "230"),
    ] {
        whiskey(person, name, &[price], &["0.5"]).await?;
    }
    Ok(())
}

async fn price_and_rating(app: &Application, person: &User) -> Value {
    shown(app, person, "price_and_rating").await
}

fn best_buy(shown: &Value) -> &Value {
    let place = shown["chart"]["best_buy"]
        .as_u64()
        .and_then(|place| usize::try_from(place).ok());
    &shown["chart"]["whiskeys"][place.unwrap_or(usize::MAX)]
}

/// Name, price and stars of each dot, in order.
fn dots(shown: &Value) -> Vec<[&str; 3]> {
    let whiskeys = shown["chart"]["whiskeys"].as_array();
    whiskeys
        .into_iter()
        .flatten()
        .map(|whiskey| ["name", "price", "stars"].map(|field| whiskey[field].as_str().unwrap_or("not text")))
        .collect()
}

#[laravel::test]
async fn story_7_3_matches_fixture(app: Application) -> laravel::Result<()> {
    let person = fixture_person(&app).await?;
    let shown = price_and_rating(&app, &person).await;
    assert_eq!(
        dots(&shown),
        [
            ["Ember Teacup", "0.00", "2.5"],
            ["Fallow Kite", "25.00", "3.5"],
            ["Gravel Moon", "27.50", "3.0"],
            ["Amber Finch", "35.00", "3.5"],
            ["Brass Kettledrum", "55.00", "4.5"],
            ["Dusty Compass", "55.00", "4.5"],
            ["Cedar Wren", "80.00", "4.5"],
        ]
    );
    assert_eq!(best_buy(&shown)["name"], "Fallow Kite");
    assert_eq!(shown["not_counted"], 1);
    Ok(())
}

#[laravel::test]
async fn story_7_3_five_whiskeys_are_enough(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    four_dear_ones(&person).await?;
    whiskey(&person, "Never Priced", &[], &["5"]).await?;
    whiskey(&person, "Never Rated", &["10"], &[]).await?;
    assert_eq!(
        price_and_rating(&app, &person).await,
        json!({ "chart": null, "not_counted": 1 })
    );

    let fifth = whiskey(&person, "Zinc Heron", &["45.50"], &["4"]).await?;
    let shown = price_and_rating(&app, &person).await;
    assert_eq!(dots(&shown).len(), 5);
    assert_eq!(
        best_buy(&shown),
        &json!({ "id": fifth.id, "name": "Zinc Heron", "price": "45.50", "stars": "4.0" })
    );
    Ok(())
}

#[laravel::test]
async fn story_7_3_unpriced_not_plotted(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    four_dear_ones(&person).await?;
    whiskey(&person, "Zinc Heron", &["40"], &["3"]).await?;
    let unpriced = whiskey(&person, "No Price", &[], &["5", "4"]).await?;
    bought(&person, &unpriced, None, Some(date(2026, 3, 7))).await?;
    whiskey(&person, "No Bottle", &[], &["5"]).await?;
    whiskey(&person, "Never Rated", &["1"], &[]).await?;

    let shown = price_and_rating(&app, &person).await;
    let names: Vec<_> = dots(&shown).into_iter().map(|[name, ..]| name).collect();
    assert_eq!(names, ["Zinc Heron", "Dear One", "Dear Two", "Dear Three", "Dear Four"]);
    assert_eq!(best_buy(&shown)["name"], "Zinc Heron");
    assert_eq!(shown["not_counted"], 2);
    Ok(())
}

#[laravel::test]
async fn story_7_3_averages_every_bottle_with_a_price(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    four_dear_ones(&person).await?;
    let heron = whiskey(&person, "Zinc Heron", &["0"], &["3", "3", "4.5", "4.5"]).await?;
    bought(&person, &heron, None, None).await?;
    let day = date(2026, 3, 7);
    create!(Bottle {
        user: &person,
        product: &heron,
        status: BottleStatus::Open,
        opened_on: day,
        price: "10.00".parse::<Decimal>()?,
    })
    .await?;
    create!(Bottle {
        user: &person,
        product: &heron,
        status: BottleStatus::Finished,
        finished_on: day,
        price: "20.02".parse::<Decimal>()?,
    })
    .await?;
    // 30.02 / 3 is 10.0067, and 15 / 4 is exactly halfway, 3.75.
    assert_eq!(
        dots(&price_and_rating(&app, &person).await)[0],
        ["Zinc Heron", "10.01", "3.8"]
    );
    bought(&person, &heron, Some("10.00"), None).await?;
    // 40.02 / 4 is exactly halfway, 10.005.
    assert_eq!(dots(&price_and_rating(&app, &person).await)[0][1], "10.01");
    Ok(())
}

#[laravel::test]
async fn story_7_3_best_buy_tie_goes_to_cheaper(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    four_dear_ones(&person).await?;
    whiskey(&person, "Amber Finch", &["40"], &["4.5"]).await?;
    whiskey(&person, "Zinc Heron", &["39.99"], &["4.5"]).await?;
    whiskey(&person, "Cheap Teacup", &["5"], &["4"]).await?;
    assert_eq!(best_buy(&price_and_rating(&app, &person).await)["name"], "Zinc Heron");
    Ok(())
}

#[laravel::test]
async fn story_7_3_best_buy_full_tie_goes_by_name_then_id(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    four_dear_ones(&person).await?;
    // The way people read names: capitals don't count.
    whiskey(&person, "Zinc Heron", &["40"], &["4.5"]).await?;
    let first = whiskey(&person, "amber finch", &["40"], &["4.5"]).await?;
    let second = whiskey(&person, "Amber Finch", &["40"], &["4.5"]).await?;

    let shown = price_and_rating(&app, &person).await;
    assert_eq!(best_buy(&shown)["id"], first.id);
    assert_eq!(shown["chart"]["whiskeys"][1]["id"], second.id);
    assert_eq!(dots(&shown)[2][0], "Zinc Heron");
    Ok(())
}

#[laravel::test]
async fn story_7_3_best_buy_costs_the_median_at_most(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    for (name, price, stars) in [
        ("Ten", "10", "1"),
        ("Twenty", "20", "2"),
        ("Thirty", "30", "3"),
        ("Forty", "40", "4"),
        ("Fifty", "50", "5"),
    ] {
        whiskey(&person, name, &[price], &[stars]).await?;
    }
    // The median itself counts.
    assert_eq!(best_buy(&price_and_rating(&app, &person).await)["name"], "Thirty");
    // Of 6 it's halfway between the middle two, $35.
    whiskey(&person, "Sixty", &["60"], &["5"]).await?;
    assert_eq!(best_buy(&price_and_rating(&app, &person).await)["name"], "Thirty");
    Ok(())
}

#[laravel::test]
async fn story_7_3_a_median_two_whiskeys_share_counts_for_both(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    for (name, price, stars) in [
        ("Ten", "10", "1"),
        ("Twenty", "20", "2"),
        ("Thirty", "33.33", "3"),
        ("Also Thirty", "33.33", "4"),
        ("Fifty", "50", "5"),
        ("Sixty", "60", "5"),
    ] {
        whiskey(&person, name, &[price], &[stars]).await?;
    }
    assert_eq!(best_buy(&price_and_rating(&app, &person).await)["name"], "Also Thirty");
    Ok(())
}

#[laravel::test]
async fn story_7_3_compares_before_rounding(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    four_dear_ones(&person).await?;
    // Both show as $10.00, but the second one costs a third of a cent less.
    whiskey(&person, "Amber Finch", &["10.00", "10.00", "10.01"], &["4"]).await?;
    whiskey(&person, "Zinc Heron", &["10.00"], &["4"]).await?;
    let shown = price_and_rating(&app, &person).await;
    assert_eq!(best_buy(&shown)["name"], "Zinc Heron");
    assert_eq!(
        dots(&shown)[..2],
        [["Zinc Heron", "10.00", "4.0"], ["Amber Finch", "10.00", "4.0"]]
    );

    // Both show as 4.3 stars: 4.25 for $5, and 4.33 for $20.
    whiskey(&person, "Cheap Teacup", &["5"], &["4", "4.5"]).await?;
    whiskey(&person, "Brass Kettledrum", &["20"], &["4", "4.5", "4.5"]).await?;
    let shown = price_and_rating(&app, &person).await;
    assert_eq!(dots(&shown)[0], ["Cheap Teacup", "5.00", "4.3"]);
    assert_eq!(best_buy(&shown)["name"], "Brass Kettledrum");
    assert_eq!(best_buy(&shown)["stars"], "4.3");
    Ok(())
}

/// The database writes 3.5 / 3 with more digits than 7 / 6, in stars and in dollars.
#[laravel::test]
async fn story_7_3_the_same_average_of_more_numbers_is_a_tie(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    for name in ["Dear One", "Dear Two", "Dear Three", "Dear Four"] {
        whiskey(&person, name, &["200"], &["0.5"]).await?;
    }
    whiskey(&person, "Zinc Heron", &["20"], &["1", "1", "1.5"]).await?;
    whiskey(&person, "Amber Finch", &["30"], &["1", "1", "1", "1", "1", "2"]).await?;
    assert_eq!(best_buy(&price_and_rating(&app, &person).await)["name"], "Zinc Heron");

    whiskey(&person, "Ember Teacup", &["1", "1", "1", "1", "1", "2"], &["2"]).await?;
    whiskey(&person, "Fallow Kite", &["1", "1", "1.5"], &["2"]).await?;
    assert_eq!(best_buy(&price_and_rating(&app, &person).await)["name"], "Ember Teacup");
    Ok(())
}

#[laravel::test]
async fn sec_7_3_only_my_bottles_and_tastings(app: Application) -> laravel::Result<()> {
    let (me, other) = (User::factory().create().await?, User::factory().create().await?);
    let mut products = Vec::new();
    for (name, price) in [
        ("One", "10"),
        ("Two", "20"),
        ("Three", "30"),
        ("Four", "40"),
        ("Five", "50"),
    ] {
        products.push(whiskey(&me, name, &[price], &["3"]).await?);
    }
    let unpriced = whiskey(&me, "No Price", &[], &["5"]).await?;
    let unrated = whiskey(&me, "No Rating", &["15"], &[]).await?;
    let before = price_and_rating(&app, &me).await;
    assert_eq!(dots(&before).len(), 5);
    assert_eq!(before["not_counted"], 1);

    for product in products.iter().chain([&unpriced, &unrated]) {
        add(&other, product, &["1"], &["5"]).await?;
    }
    whiskey(&other, "Only Theirs", &["1"], &["5"]).await?;
    whiskey(&other, "Theirs Without Price", &[], &["5"]).await?;
    assert_eq!(price_and_rating(&app, &me).await, before);

    let theirs = price_and_rating(&app, &other).await;
    assert_eq!(dots(&theirs).len(), 8);
    assert!(
        dots(&theirs)
            .iter()
            .all(|[_, price, stars]| (*price, *stars) == ("1.00", "5.0"))
    );
    assert_eq!(theirs["not_counted"], 1);
    Ok(())
}

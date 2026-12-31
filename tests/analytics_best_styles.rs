//! Which styles someone rates best (story 7.12).

mod common;

use app::models::{Product, Style, User};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::civil::date;
use serde_json::{Value, json};

use common::analytics::{fixture_person, rated, shown};

/// One whiskey of these styles, rated this often.
async fn rate(person: &User, styles: &[Style], stars: &[&str]) -> laravel::Result<()> {
    let product = create!(Product::factory() { styles: styles.to_vec() }).await?;
    for stars in stars {
        rated(person, &product, stars, date(2026, 3, 7)).await?;
    }
    Ok(())
}

fn style(name: &str, place: i64, stars: &str, whiskeys: i64) -> Value {
    json!({ "style": name, "place": place, "stars": stars, "whiskeys": whiskeys })
}

async fn chart(app: &Application, person: &User) -> Value {
    shown(app, person, "best_styles").await["chart"].clone()
}

#[laravel::test]
async fn story_7_12_matches_fixture(app: Application) -> laravel::Result<()> {
    let person = fixture_person(&app).await?;
    let expected = json!({
        "chart": [style("wheated", 1, "4.5", 2), style("bourbon", 2, "3.9", 5)],
        "not_counted": 1,
    });
    assert_eq!(shown(&app, &person, "best_styles").await, expected);
    Ok(())
}

#[laravel::test]
async fn story_7_12_needs_2_styles_with_2_rated_whiskeys(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    rate(&person, &[Style::Irish], &["4"]).await?;
    rate(&person, &[Style::Irish], &["3"]).await?;
    // Two ratings of one whiskey are still one whiskey.
    rate(&person, &[Style::Canadian], &["4", "4"]).await?;
    assert_eq!(chart(&app, &person).await, Value::Null);

    rate(&person, &[Style::Canadian], &["5"]).await?;
    let expected = json!([style("canadian", 1, "4.5", 2), style("irish", 2, "3.5", 2)]);
    assert_eq!(chart(&app, &person).await, expected);
    Ok(())
}

#[laravel::test]
async fn story_7_12_each_whiskey_counts_once(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    // 5 and 2 make 3.5. By rating it would be 4.25.
    rate(&person, &[Style::Irish, Style::Canadian], &["5", "5", "5"]).await?;
    rate(&person, &[Style::Irish, Style::Canadian], &["2"]).await?;
    let shown = chart(&app, &person).await;
    assert_eq!((&shown[0]["stars"], &shown[1]["stars"]), (&json!("3.5"), &json!("3.5")));
    Ok(())
}

#[laravel::test]
async fn story_7_12_highest_before_rounding_then_more_whiskeys(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    for (style, whiskeys) in [
        // 4.25 and 4.333…, both shown as 4.3.
        (Style::Irish, vec!["4", "4.5", "4", "4.5"]),
        (Style::Canadian, vec!["4", "4.5", "4.5"]),
        // 13 / 12 both times, which the database writes with more or fewer digits.
        (Style::Tennessee, vec!["1.5", "1", "1", "1", "1", "1"]),
        (Style::Wheated, ["1.5", "1", "1", "1", "1", "1"].repeat(2)),
    ] {
        for stars in whiskeys {
            rate(&person, &[style], &[stars]).await?;
        }
    }
    let expected = json!([
        style("canadian", 1, "4.3", 3),
        style("irish", 2, "4.3", 4),
        style("wheated", 3, "1.1", 12),
        style("tennessee", 3, "1.1", 6),
    ]);
    assert_eq!(chart(&app, &person).await, expected);
    Ok(())
}

#[laravel::test]
async fn sec_7_12_only_my_ratings(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let other = User::factory().create().await?;
    let mut products = Vec::new();
    for style in [Style::Irish, Style::Irish, Style::Canadian, Style::Canadian] {
        products.push(create!(Product::factory() { styles: vec![style] }).await?);
    }
    let day = date(2026, 3, 7);
    for product in &products {
        rated(&other, product, "5", day).await?;
    }
    rate(&other, &[], &["5"]).await?;
    for product in &products[..3] {
        rated(&person, product, "2", day).await?;
    }
    let nothing = json!({ "chart": null, "not_counted": 0 });
    assert_eq!(shown(&app, &person, "best_styles").await, nothing);

    rated(&person, &products[3], "3", day).await?;
    let expected = json!([style("canadian", 1, "2.5", 2), style("irish", 2, "2.0", 2)]);
    assert_eq!(chart(&app, &person).await, expected);
    Ok(())
}

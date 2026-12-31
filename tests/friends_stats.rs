//! Story 8.12: what a friend's visible shelf says about their taste. The shelf and every number were worked out by hand
//! first, in `docs/tech/friend-stats-expected.md`.

mod common;

use app::models::ShelfState::{Owned, Tasted, Wishlist};
use app::models::{Availability, FlavorTag, Product, ProductStatus, Release, ShelfEntry, ShelfState, Style, User};
use app::stash::{NewBottles, bottles};
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::civil::{Date, date};
use serde_json::{Value, json};

use common::analytics::{finished, rated};
use common::friends::{befriend, share};
use common::{add_bottles, bourbon, put_on_shelf};

const EARLIER: Date = date(2026, 1, 10);
const LATER: Date = date(2026, 4, 2);

async fn two_friends() -> laravel::Result<(User, User)> {
    let (me, robin) = (User::factory().create().await?, User::factory().create().await?);
    befriend(&robin, &me).await?;
    Ok((me, robin))
}

async fn whiskey(name: &str, distillery: &str, styles: &[Style], rarity: Availability) -> laravel::Result<Product> {
    create!(Product::factory().approved() {
        name: name,
        distillery_name: distillery,
        styles: styles.to_vec(),
        availability: rarity,
    })
    .await
}

async fn tasted(person: &User, product: &Product, on: Date, stars: &str, flavors: &[&str]) -> laravel::Result<()> {
    let tasting = rated(person, product, stars, on).await?;
    let mut ids = Vec::new();
    for name in flavors {
        let tag = FlavorTag::query().filter(FlavorTag::name.eq(*name));
        ids.push(tag.first_or_fail().await?.id);
    }
    tasting.flavor_tags().sync(&ids).await?;
    Ok(())
}

async fn on_shelf(person: &User, product: &Product, state: ShelfState) -> laravel::Result<()> {
    create!(ShelfEntry {
        user: person,
        product: product,
        state: state
    })
    .await?;
    Ok(())
}

/// The shelf in the document, A to I.
async fn robins_shelf(robin: &User) -> laravel::Result<()> {
    use Availability::{Allocated, Discontinued, Everyday, Limited, Wide};
    use Style::{BottledInBond, Bourbon, CaskStrength, HighRye, SingleBarrel, SmallBatch, StraightRye, Wheated};

    let finch = whiskey("Amber Finch", "Quill Hollow", &[Bourbon, SmallBatch], Wide).await?;
    let epic = create!(Release::factory() { product: &finch, availability: Allocated }).await?;
    let two = NewBottles {
        count: 2,
        ..NewBottles::default()
    };
    let sealed = add_bottles(robin, &finch, &two).await?;
    bottles::open(robin, sealed[0].id, LATER).await?;
    let of_release = NewBottles {
        count: 2,
        release_id: Some(epic.id),
        ..NewBottles::default()
    };
    let more = add_bottles(robin, &finch, &of_release).await?;
    common::remove(robin, &more[0]).await?;
    tasted(robin, &finch, LATER, "4.5", &["Caramel", "Vanilla"]).await?;

    let brass = whiskey("Brass Kettledrum", "Quill Hollow", &[Bourbon, Wheated], Limited).await?;
    put_on_shelf(robin, &brass, Some(Owned)).await?;
    // Entered the other way around, so it's the day that counts.
    tasted(robin, &brass, LATER, "4", &["Caramel", "Leather"]).await?;
    tasted(robin, &brass, EARLIER, "5", &["Cherry", "Oak"]).await?;

    let wren = whiskey("Cedar Wren", "quill hollow", &[Bourbon], Limited).await?;
    put_on_shelf(robin, &wren, Some(Tasted)).await?;
    tasted(robin, &wren, LATER, "3", &["Smoke"]).await?;
    tasted(robin, &wren, LATER, "4", &["Oak", "Vanilla"]).await?;

    let compass = whiskey("Dusty Compass", "Tern Rock", &[StraightRye], Allocated).await?;
    put_on_shelf(robin, &compass, Some(Owned)).await?;
    tasted(robin, &compass, EARLIER, "5", &["Honey", "Tobacco"]).await?;
    tasted(robin, &compass, LATER, "3.5", &["Tobacco"]).await?;

    let teacup = whiskey("Ember Teacup", "Tern Rock", &[StraightRye], Allocated).await?;
    put_on_shelf(robin, &teacup, Some(Owned)).await?;

    let kite = whiskey("Fallow Kite", "sourced (MGP)", &[Bourbon, HighRye], Everyday).await?;
    finished(robin, &kite).await?;
    on_shelf(robin, &kite, Tasted).await?;
    tasted(robin, &kite, LATER, "4", &[]).await?;

    let moon = whiskey(
        "Gravel Moon",
        "Sourced (undisclosed)",
        &[Bourbon, CaskStrength],
        Discontinued,
    )
    .await?;
    put_on_shelf(robin, &moon, Some(Tasted)).await?;
    tasted(
        robin,
        &moon,
        LATER,
        "5",
        &["Apple", "Cinnamon", "Honey", "Mint", "Nuts"],
    )
    .await?;

    let mut thimble = whiskey("Hollow Thimble", "Quill Hollow", &[Wheated], Discontinued).await?;
    put_on_shelf(robin, &thimble, Some(Owned)).await?;
    tasted(robin, &thimble, LATER, "5", &["Caramel", "Smoke"]).await?;
    laravel::model::update!(thimble {
        status: ProductStatus::Draft
    })
    .await?;

    let marigold = whiskey("Iron Marigold", "Lowmoor", &[SingleBarrel], Allocated).await?;
    on_shelf(robin, &marigold, Wishlist).await?;
    tasted(robin, &marigold, LATER, "5", &["Caramel", "Smoke"]).await?;

    // Someone else's shelf changes nothing.
    let stranger = User::factory().create().await?;
    let other = whiskey("Juniper Anvil", "Cinder Vale", &[BottledInBond], Wide).await?;
    put_on_shelf(&stranger, &other, Some(Owned)).await?;
    tasted(&stranger, &finch, LATER, "5", &["Smoke"]).await
}

async fn stats(app: &Application, me: &User, friend: &User) -> Value {
    let mut stats = Value::Null;
    app.get(format!("/friends/{}/stats", friend.id))
        .acting_as(me)
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_inertia()
        .component("Friends/Stats")
        .satisfies("stats", |shown: Value| {
            stats = shown;
            true
        });
    stats
}

/// `[["Caramel", 2]]` as the page gets it.
fn counted(what: &str, rows: &[(&str, i64)]) -> Value {
    rows.iter()
        .map(|(name, whiskeys)| json!({ what: name, "whiskeys": whiskeys }))
        .collect()
}

#[laravel::test]
async fn story_8_12_matches_the_numbers_by_hand(app: Application) -> laravel::Result<()> {
    let (me, robin) = two_friends().await?;
    robins_shelf(&robin).await?;

    let expected = json!({
        "flavors": counted("name", &[
            ("Caramel", 2),
            ("Vanilla", 2),
            ("Apple", 1),
            ("Cinnamon", 1),
            ("Honey", 1),
            ("Leather", 1),
            ("Mint", 1),
            ("Nuts", 1),
        ]),
        "more_flavors": 1,
        "styles": counted("style", &[
            ("bourbon", 5),
            ("straight_rye", 2),
            ("cask_strength", 1),
            ("high_rye", 1),
            ("small_batch", 1),
            ("wheated", 1),
        ]),
        "rarities": [1, 1, 2, 2, 1],
        "distilleries": counted("name", &[
            ("Quill Hollow", 3),
            ("Tern Rock", 2),
        ]),
        "more_distilleries": 0,
        "bought_in": 2,
    });
    assert_eq!(stats(&app, &me, &robin).await, expected);
    app.get(format!("/friends/{}/stats", robin.id))
        .acting_as(&me)
        .await
        .assert_inertia()
        .equals("profile.counts", json!({ "owned": 4, "tasted": 3 }));
    Ok(())
}

async fn tasted_from(person: &User, name: &str, distillery: &str) -> laravel::Result<()> {
    let whiskey = whiskey(name, distillery, &[Style::Bourbon], Availability::Wide).await?;
    put_on_shelf(person, &whiskey, Some(Tasted)).await
}

#[laravel::test]
async fn story_8_12_at_most_8_distilleries(app: Application) -> laravel::Result<()> {
    let (me, robin) = two_friends().await?;
    // The numbers of the distilleries, how many more there are, and what was bought in.
    let shown = async || {
        let stats = stats(&app, &me, &robin).await;
        let rows = stats["distilleries"].as_array().cloned().unwrap_or_default();
        let names: String = rows
            .iter()
            .filter_map(|row| Some(row["name"].as_str()?.replace("Hollow ", "")))
            .collect();
        (names, stats["more_distilleries"].clone(), stats["bought_in"].clone())
    };
    for number in 1..=8 {
        tasted_from(&robin, &format!("Whiskey {number}"), &format!("Hollow {number}")).await?;
    }
    assert_eq!(shown().await, ("12345678".to_owned(), json!(0), Value::Null));
    tasted_from(&robin, "From elsewhere", "sourced (MGP)").await?;
    assert_eq!(shown().await, ("12345678".to_owned(), json!(0), json!(1)));
    tasted_from(&robin, "Whiskey 9", "Hollow 9").await?;
    assert_eq!(shown().await, ("12345678".to_owned(), json!(1), json!(1)));
    tasted_from(&robin, "Whiskey 10", "Hollow 9").await?;
    assert_eq!(shown().await, ("91234567".to_owned(), json!(1), json!(1)));
    Ok(())
}

#[laravel::test]
async fn story_8_12_at_most_8_flavors(app: Application) -> laravel::Result<()> {
    let (me, robin) = two_friends().await?;
    let whiskey = bourbon("Zinc Heron").await?;
    put_on_shelf(&robin, &whiskey, Some(Tasted)).await?;
    let names = [
        "Apple", "Banana", "Caramel", "Cedar", "Cherry", "Clove", "Honey", "Mint", "Oak",
    ];
    for (day, count, more) in [(EARLIER, 8, 0), (LATER, 9, 1)] {
        tasted(&robin, &whiskey, day, "4", &names[..count]).await?;
        let stats = stats(&app, &me, &robin).await;
        let first: Vec<_> = names[..8].iter().map(|name| (*name, 1)).collect();
        assert_eq!(stats["flavors"], counted("name", &first));
        assert_eq!(stats["more_flavors"], more);
    }
    Ok(())
}

/// Unapproved ones, wishes and only finished bottles, each by itself. And no price, number of bottles or date.
#[laravel::test]
async fn sec_8_12_only_the_visible_shelf_counts(app: Application) -> laravel::Result<()> {
    let (me, robin) = two_friends().await?;
    let nothing = json!({
        "flavors": [], "more_flavors": 0, "styles": [], "rarities": [0, 0, 0, 0, 0],
        "distilleries": [], "more_distilleries": 0, "bought_in": null,
    });
    assert_eq!(stats(&app, &me, &robin).await, nothing);

    let wanted = bourbon("Iron Marigold").await?;
    put_on_shelf(&robin, &wanted, Some(Wishlist)).await?;
    tasted(&robin, &wanted, LATER, "5", &["Caramel"]).await?;
    for status in [ProductStatus::Draft, ProductStatus::Rejected] {
        let hidden = create!(Product::factory() { name: format!("Hidden {status:?}"), status: status }).await?;
        on_shelf(&robin, &hidden, Owned).await?;
        tasted(&robin, &hidden, LATER, "5", &["Caramel"]).await?;
    }
    // Rated, and not on the shelf at all.
    tasted(&robin, &bourbon("Paper Lantern").await?, LATER, "5", &["Caramel"]).await?;
    assert_eq!(stats(&app, &me, &robin).await, nothing);

    // Only a finished bottle left: it counts as tasted, and nothing says why.
    let gone = bourbon("Fallow Kite").await?;
    finished(&robin, &gone).await?;
    on_shelf(&robin, &gone, Tasted).await?;
    let shown = stats(&app, &me, &robin).await;
    assert_eq!(shown["rarities"], json!([1, 0, 0, 0, 0]));

    robins_shelf(&robin).await?;
    let page = app
        .get(format!("/friends/{}/stats", robin.id))
        .acting_as(&me)
        .await
        .text();
    for secret in [
        "price",
        "sealed",
        "bottles",
        "finished",
        "2026-",
        "Hollow Thimble",
        "Lowmoor",
    ] {
        assert!(!page.contains(secret), "{secret}");
    }
    Ok(())
}

#[laravel::test]
async fn sec_8_12_a_private_stash_has_no_stats(app: Application) -> laravel::Result<()> {
    let (me, mut robin) = two_friends().await?;
    robins_shelf(&robin).await?;
    for wishlist in [true, false] {
        share(&mut robin, (false, wishlist, true)).await?;
        assert_eq!(stats(&app, &me, &robin).await, Value::Null);
        let page = app.get(format!("/friends/{}/stats", robin.id)).acting_as(&me).await;
        page.assert_inertia()
            .equals("profile.shares.stash", false)
            .equals("profile.counts", Value::Null);
    }
    // At the next request, whatever the wishlist's switch says.
    share(&mut robin, (true, false, false)).await?;
    assert_ne!(stats(&app, &me, &robin).await, Value::Null);
    Ok(())
}

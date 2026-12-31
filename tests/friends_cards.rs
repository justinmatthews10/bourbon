//! The cards on the Friends page: what a friend owns at a glance (story 8.7).

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use app::models::ShelfState::{Owned, Tasted, Wishlist};
use app::models::{Availability, BottleStatus, Product, ProductStatus, User};
use app::stash::{bottles, shelf};
use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use laravel::time::civil::date;
use serde_json::{Value, json};

use common::friends::{befriend, share};
use common::{add_one, bourbon, put_on_shelf, suggested_by};

async fn friend_of(me: &User, name: &str) -> laravel::Result<User> {
    let friend = create!(User::factory() { name: name }).await?;
    befriend(&friend, me).await?;
    Ok(friend)
}

async fn cards(app: &Application, me: &User) -> Vec<Value> {
    let mut cards = Vec::new();
    app.get("/friends")
        .acting_as(me)
        .await
        .assert_ok()
        .assert_inertia()
        .satisfies("friends", |friends: Vec<Value>| {
            cards = friends;
            true
        });
    cards
}

/// The only friend's.
async fn card(app: &Application, me: &User) -> Value {
    let mut cards = cards(app, me).await;
    assert_eq!(cards.len(), 1);
    cards.remove(0)
}

/// Each whiskey on it, with my mark.
fn bottles_on(card: &Value) -> Vec<(&str, Option<&str>)> {
    let bottles = card["bottles"].as_array().into_iter().flatten();
    bottles
        .map(|one| {
            (
                one["product"]["name"].as_str().unwrap_or_default(),
                one["mark"].as_str(),
            )
        })
        .collect()
}

fn names_on(card: &Value) -> Vec<&str> {
    bottles_on(card).into_iter().map(|(name, _)| name).collect()
}

#[laravel::test]
async fn story_8_7_cards_show_the_4_newest_they_own(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let me = User::factory().create().await?;
    let robin = friend_of(&me, "Robin Ashdown").await?;
    let mut whiskeys = Vec::new();
    for name in ["First", "Second", "Third", "Fourth"] {
        app.travel(1.hour());
        let whiskey = bourbon(name).await?;
        add_one(&robin, &whiskey).await?;
        whiskeys.push(whiskey);
    }
    let four = card(&app, &me).await;
    assert_eq!(names_on(&four), ["Fourth", "Third", "Second", "First"]);
    assert_eq!((&four["owned"], &four["more"]), (&json!(4), &json!(0)));

    // Two at the same moment go by name, whatever their capitals.
    app.travel(1.hour());
    for name in ["zinc Heron", "Anvil"] {
        add_one(&robin, &bourbon(name).await?).await?;
    }
    // Neither of these is something they own.
    for (name, state) in [("Only Tasted", Tasted), ("Only Wanted", Wishlist)] {
        put_on_shelf(&robin, &bourbon(name).await?, Some(state)).await?;
    }
    let more = card(&app, &me).await;
    assert_eq!(names_on(&more), ["Anvil", "zinc Heron", "Fourth", "Third"]);
    assert_eq!((&more["owned"], &more["more"]), (&json!(6), &json!(2)));

    // A new bottle of one that was there already makes it the newest.
    app.travel(1.hour());
    let again = add_one(&robin, &whiskeys[0]).await?;
    put_on_shelf(&me, &whiskeys[0], Some(Wishlist)).await?;
    put_on_shelf(&me, &whiskeys[3], Some(Owned)).await?;
    let mine = card(&app, &me).await;
    let expected = [
        ("First", Some("want")),
        ("Anvil", None),
        ("zinc Heron", None),
        ("Fourth", Some("own")),
    ];
    assert_eq!(bottles_on(&mine), expected);

    // Friends don't see finished bottles, so that one doesn't count for the order either.
    bottles::finish(&robin, again.id, BottleStatus::Sealed, date(2026, 5, 1)).await?;
    assert_eq!(
        names_on(&card(&app, &me).await),
        ["Anvil", "zinc Heron", "Fourth", "Third"]
    );
    Ok(())
}

#[laravel::test]
async fn story_8_7_cards_are_by_name_and_hold_only_what_they_show(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let zoe = create!(User::factory() { name: "zoe", username: "zoe_z" }).await?;
    befriend(&me, &zoe).await?;
    friend_of(&me, "Bea").await?;
    let mut whiskey = bourbon("Zinc Heron").await?;
    update!(whiskey {
        availability: Availability::Allocated
    })
    .await?;
    add_one(&zoe, &whiskey).await?;

    let cards = cards(&app, &me).await;
    let names: Vec<_> = cards.iter().map(|card| &card["name"]).collect();
    assert_eq!(names, ["Bea", "zoe"]);
    let empty = json!({
        "id": cards[0]["id"], "name": "Bea", "username": null,
        "owned": 0, "wished": 0, "bottles": [], "more": 0, "hint": null,
    });
    assert_eq!(cards[0], empty);

    let fields = |value: &Value| -> Vec<String> {
        value
            .as_object()
            .into_iter()
            .flatten()
            .map(|(key, _)| key.clone())
            .collect()
    };
    assert_eq!(cards[1]["username"], "zoe_z");
    assert_eq!(fields(&cards[1]).len(), fields(&empty).len());
    assert_eq!(fields(&cards[1]["bottles"][0]), ["product", "mark"]);
    let mut shown = fields(&cards[1]["bottles"][0]["product"]);
    shown.sort_unstable();
    // Facts of the catalog, the same for everyone.
    let facts = [
        "age_years",
        "availability",
        "brand",
        "id",
        "name",
        "photo_url",
        "proof",
        "review",
        "styles",
    ];
    assert_eq!(shown, facts);
    Ok(())
}

#[laravel::test]
async fn story_8_7_hint_prefers_what_i_want(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let robin = friend_of(&me, "Robin Ashdown").await?;
    let hint = async || card(&app, &me).await["hint"].clone();
    assert_eq!(hint().await, Value::Null);

    // One we both own is nothing to find.
    let both = bourbon("Both").await?;
    add_one(&robin, &both).await?;
    add_one(&me, &both).await?;
    assert_eq!(hint().await, Value::Null);

    let tasted = bourbon("Tasted").await?;
    put_on_shelf(&robin, &tasted, Some(Tasted)).await?;
    assert_eq!(hint().await, json!({ "kind": "new", "count": 1 }));
    let owned = bourbon("Owned").await?;
    add_one(&robin, &owned).await?;
    assert_eq!(hint().await, json!({ "kind": "new", "count": 2 }));

    // They only tasted it, so there's none to have a pour of.
    put_on_shelf(&me, &tasted, Some(Wishlist)).await?;
    assert_eq!(hint().await, json!({ "kind": "new", "count": 1 }));
    // From here on something is new as well.
    add_one(&robin, &bourbon("Another").await?).await?;
    put_on_shelf(&me, &owned, Some(Wishlist)).await?;
    assert_eq!(hint().await, json!({ "kind": "want", "count": 1 }));
    Ok(())
}

#[laravel::test]
async fn sec_8_7_cards_follow_the_switches(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let mut lee = friend_of(&me, "Lee Farrow").await?;
    let owned = bourbon("Owned One").await?;
    add_one(&lee, &owned).await?;
    put_on_shelf(&me, &owned, Some(Wishlist)).await?;
    for number in 0..6 {
        put_on_shelf(&lee, &bourbon(&format!("Wanted {number}")).await?, Some(Wishlist)).await?;
    }

    // What's owned, wished, on the card, how many more, and whether there's a hint.
    let wanted: &[&str] = &["Wanted 5", "Wanted 4", "Wanted 3", "Wanted 2"];
    for (switches, owns, wishes, on_card, more, hinted) in [
        ((true, true, true), json!(1), json!(6), &["Owned One"][..], 0, true),
        ((true, false, false), json!(1), Value::Null, &["Owned One"], 0, true),
        ((false, true, true), Value::Null, json!(6), wanted, 2, false),
        ((false, false, true), Value::Null, Value::Null, &[], 0, false),
    ] {
        share(&mut lee, switches).await?;
        let card = card(&app, &me).await;
        assert_eq!((&card["owned"], &card["wished"]), (&owns, &wishes), "{switches:?}");
        assert_eq!(names_on(&card), on_card, "{switches:?}");
        assert_eq!(card["more"], more, "{switches:?}");
        assert_eq!(card["hint"].is_object(), hinted, "{switches:?}");
    }

    // Someone who shares less doesn't change what's on the card of someone else.
    let kim = friend_of(&me, "Kim Larkspur").await?;
    add_one(&kim, &owned).await?;
    let both = cards(&app, &me).await;
    assert_eq!((names_on(&both[0]), names_on(&both[1])), (vec!["Owned One"], vec![]));
    Ok(())
}

/// Not in the pictures, nor in a number that would give it away.
#[laravel::test]
async fn sec_8_7_cards_say_nothing_of_unapproved_or_finished(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let mut robin = friend_of(&me, "Robin Ashdown").await?;
    let mut hidden = create!(Product::factory() { name: "Hidden", status: ProductStatus::Draft }).await?;
    suggested_by(&robin, &hidden).await?;
    add_one(&robin, &hidden).await?;
    let mut wished = create!(Product::factory() { name: "Hidden Wish", status: ProductStatus::Draft }).await?;
    suggested_by(&robin, &wished).await?;
    shelf::put_on_wishlist(&robin, wished.id, None).await?;
    let gone = bourbon("Gone").await?;
    let last = add_one(&robin, &gone).await?;
    bottles::finish(&robin, last.id, BottleStatus::Sealed, date(2026, 5, 1)).await?;
    put_on_shelf(&me, &gone, Some(Tasted)).await?;

    for status in [ProductStatus::Draft, ProductStatus::Rejected] {
        update!(hidden { status: status }).await?;
        update!(wished { status: status }).await?;
        for (stash, wishlist) in [(true, true), (false, true)] {
            share(&mut robin, (stash, wishlist, true)).await?;
            let card = card(&app, &me).await;
            assert_eq!(card["owned"], if stash { json!(0) } else { Value::Null });
            assert_eq!(card["wished"], 0);
            assert_eq!((&card["bottles"], &card["more"]), (&json!([]), &json!(0)));
            assert_eq!(card["hint"], Value::Null);
        }
    }
    Ok(())
}

#[laravel::test]
async fn story_8_7_many_friends_take_no_more_queries(app: Application) -> laravel::Result<()> {
    let queries = Arc::new(AtomicUsize::new(0));
    let counter = queries.clone();
    db::listen(move |_| {
        counter.fetch_add(1, Ordering::Relaxed);
    });
    let mut whiskeys = Vec::new();
    for number in 0..6 {
        whiskeys.push(bourbon(&format!("Zinc Heron {number}")).await?);
    }

    let mut counts = Vec::new();
    for size in [1, 30] {
        let me = User::factory().create().await?;
        put_on_shelf(&me, &whiskeys[5], Some(Wishlist)).await?;
        for number in 0..size {
            let mut friend = friend_of(&me, &format!("Friend {number}")).await?;
            // The first shares everything, and after that some share only a wishlist.
            share(&mut friend, (number % 3 != 1, true, true)).await?;
            for whiskey in &whiskeys[1..] {
                add_one(&friend, whiskey).await?;
            }
            put_on_shelf(&friend, &whiskeys[0], Some(Wishlist)).await?;
        }
        queries.store(0, Ordering::Relaxed);
        let cards = cards(&app, &me).await;
        counts.push(queries.load(Ordering::Relaxed));
        assert_eq!(cards.len(), size);
        for card in cards {
            let shown = card["bottles"].as_array().map_or(0, Vec::len);
            assert_eq!(shown, if card["owned"].is_null() { 1 } else { 4 });
        }
    }
    println!("queries: {counts:?}");
    assert!(counts[0] > 0);
    assert_eq!(counts[0], counts[1]);
    Ok(())
}

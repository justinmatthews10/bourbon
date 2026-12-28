//! Which friends own, tasted or want a whiskey, on its page (story 8.6).

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use app::models::FriendshipState::Waiting;
use app::models::ShelfState::{Owned, Tasted, Wishlist};
use app::models::{BottleStatus, Product, ProductStatus, Tasting, User};
use app::stash::bottles;
use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::civil::{Date, date};
use serde_json::{Value, json};

use common::friends::{befriend, between, block, share};
use common::{add_one, bourbon, put_on_shelf};

/// What the whiskey's page says about friends.
async fn shown(app: &Application, viewer: &User, product: &Product) -> Vec<Value> {
    let mut friends = Vec::new();
    app.get(format!("/catalog/{}", product.id))
        .acting_as(viewer)
        .await
        .assert_ok()
        .assert_inertia()
        .satisfies("friends", |shown: Vec<Value>| {
            friends = shown;
            true
        });
    friends
}

async fn rated(person: &User, product: &Product, day: Date, stars: &str, nose: &str) -> laravel::Result<Tasting> {
    create!(Tasting {
        user: person,
        product: product,
        tasted_on: day,
        stars: stars.parse::<Decimal>()?,
        nose: nose,
    })
    .await
}

async fn friend_of(viewer: &User, name: &str) -> laravel::Result<User> {
    let person = create!(User::factory() { name: name }).await?;
    befriend(&person, viewer).await?;
    Ok(person)
}

#[laravel::test]
async fn story_8_6_only_friends_listed(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let (heron, other) = (bourbon("Zinc Heron").await?, bourbon("Tin Weathervane").await?);

    let owner = create!(User::factory() { name: "adam", username: "wren_h" }).await?;
    befriend(&owner, &me).await?;
    add_one(&owner, &heron).await?;
    let taster = friend_of(&me, "Bea").await?;
    put_on_shelf(&taster, &heron, Some(Tasted)).await?;
    rated(&taster, &heron, date(2026, 3, 7), "3.5", "Mint").await?;
    let hunter = friend_of(&me, "Cleo").await?;
    put_on_shelf(&hunter, &heron, Some(Wishlist)).await?;
    // Has another whiskey only.
    let elsewhere = friend_of(&me, "Dot").await?;
    add_one(&elsewhere, &other).await?;

    // Everyone else has it too.
    add_one(&me, &heron).await?;
    let stranger = User::factory().create().await?;
    let asked = User::factory().create().await?;
    between(&asked, &me, Waiting).await?;
    let blocked = friend_of(&me, "Eve").await?;
    block(&blocked, &me).await?;
    for person in [&stranger, &asked, &blocked] {
        add_one(person, &heron).await?;
    }

    assert_eq!(
        shown(&app, &me, &heron).await,
        [
            json!({
                "friend": { "id": owner.id, "name": "adam", "username": "wren_h" },
                "state": "owned", "stars": null, "note": null,
            }),
            json!({
                "friend": { "id": taster.id, "name": "Bea", "username": null },
                "state": "tasted", "stars": "3.5", "note": null,
            }),
            json!({
                "friend": { "id": hunter.id, "name": "Cleo", "username": null },
                "state": "wishlist", "stars": null, "note": null,
            }),
        ]
    );
    assert!(shown(&app, &stranger, &heron).await.is_empty());
    Ok(())
}

#[laravel::test]
async fn story_8_6_shows_the_latest_stars_as_they_are(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let (heron, other) = (bourbon("Zinc Heron").await?, bourbon("Tin Weathervane").await?);
    let mut friend = friend_of(&me, "Bea").await?;
    share(&mut friend, (true, true, true)).await?;
    put_on_shelf(&friend, &heron, Some(Tasted)).await?;

    // Latest by day, then by which was entered last. Mine, and one of another whiskey, don't count.
    rated(&friend, &heron, date(2026, 5, 1), "2", "Dust").await?;
    let latest = rated(&friend, &heron, date(2026, 5, 1), "4", "Fig").await?;
    rated(&friend, &heron, date(2026, 4, 30), "1", "Glue").await?;
    rated(&friend, &other, date(2026, 6, 1), "0.5", "Smoke").await?;
    rated(&me, &heron, date(2026, 6, 1), "5", "Honey").await?;

    let line = &shown(&app, &me, &heron).await[0];
    assert_eq!(line["stars"], "4");
    assert_eq!(line["note"], json!({ "nose": "Fig", "palate": null, "finish": null }));

    latest.delete().await?;
    assert_eq!(shown(&app, &me, &heron).await[0]["stars"], "2");
    Ok(())
}

#[laravel::test]
async fn story_8_6_notes_follow_the_switch(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let heron = bourbon("Zinc Heron").await?;
    let mut friend = friend_of(&me, "Bea").await?;
    put_on_shelf(&friend, &heron, Some(Tasted)).await?;
    let mut tasting = rated(&friend, &heron, date(2026, 5, 1), "4", "Fig").await?;
    update!(tasting {
        palate: "Rye bread",
        finish: "Long"
    })
    .await?;
    let note = async || shown(&app, &me, &heron).await[0]["note"].clone();

    assert_eq!(note().await, Value::Null);
    share(&mut friend, (true, true, true)).await?;
    assert_eq!(
        note().await,
        json!({ "nose": "Fig", "palate": "Rye bread", "finish": "Long" })
    );
    share(&mut friend, (true, true, false)).await?;
    assert_eq!(note().await, Value::Null);

    // A rating without words has no note to show. Each part counts on its own.
    share(&mut friend, (true, true, true)).await?;
    update!(tasting {
        nose: None,
        palate: None,
        finish: None
    })
    .await?;
    assert_eq!(note().await, Value::Null);
    update!(tasting { palate: "Rye bread" }).await?;
    assert_eq!(note().await["palate"], "Rye bread");
    update!(tasting {
        palate: None,
        finish: "Long"
    })
    .await?;
    assert_eq!(note().await["finish"], "Long");
    Ok(())
}

/// What a page shows for each state and each pair of switches: the state and the stars, or nothing at all.
#[laravel::test]
async fn sec_8_6_switches_hide_the_state_and_the_stars(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    for state in [Owned, Tasted, Wishlist] {
        let product = bourbon(&format!("Zinc {state:?}")).await?;
        let mut friend = friend_of(&me, "Bea").await?;
        put_on_shelf(&friend, &product, Some(state)).await?;
        rated(&friend, &product, date(2026, 5, 1), "4", "Fig").await?;
        let word = serde_json::to_value(state)?;

        for (stash, wishlist) in [(true, true), (true, false), (false, true), (false, false)] {
            share(&mut friend, (stash, wishlist, true)).await?;
            let lines = shown(&app, &me, &product).await;
            let visible = if state == Wishlist { wishlist } else { stash };
            assert_eq!(lines.len(), usize::from(visible), "{state:?} {stash} {wishlist}");
            for line in lines {
                assert_eq!(line["state"], word);
                assert_eq!(line["stars"].is_string(), stash);
                assert_eq!(line["note"].is_object(), stash);
            }
        }
    }
    Ok(())
}

#[laravel::test]
async fn sec_8_6_only_finished_bottles_look_tasted(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let heron = bourbon("Zinc Heron").await?;
    let friend = friend_of(&me, "Bea").await?;
    let bottle = add_one(&friend, &heron).await?;
    bottles::finish(&friend, bottle.id, BottleStatus::Sealed, date(2026, 5, 9)).await?;

    let lines = shown(&app, &me, &heron).await;
    assert_eq!(
        lines,
        [json!({
            "friend": { "id": friend.id, "name": "Bea", "username": null },
            "state": "tasted", "stars": null, "note": null,
        })]
    );
    Ok(())
}

/// Whoever suggested a whiskey can open its page before anyone approved it. It says nothing about friends.
#[laravel::test]
async fn sec_8_6_an_unapproved_whiskey_shows_nobody(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let friend = friend_of(&me, "Bea").await?;
    let mut mine = bourbon("Zinc Heron").await?;
    common::suggested_by(&me, &mine).await?;
    add_one(&friend, &mine).await?;
    assert_eq!(shown(&app, &me, &mine).await.len(), 1);

    for status in [ProductStatus::Draft, ProductStatus::Rejected] {
        update!(mine { status: status }).await?;
        assert!(shown(&app, &me, &mine).await.is_empty(), "{status:?}");
    }
    Ok(())
}

#[laravel::test]
async fn story_8_6_many_friends_take_no_more_queries(app: Application) -> laravel::Result<()> {
    let queries = Arc::new(AtomicUsize::new(0));
    let counter = queries.clone();
    db::listen(move |_| {
        counter.fetch_add(1, Ordering::Relaxed);
    });

    let mut counts = Vec::new();
    for size in [1, 30] {
        let me = User::factory().create().await?;
        let product = bourbon(&format!("Zinc Heron {size}")).await?;
        for number in 0..size {
            let mut friend = friend_of(&me, &format!("Friend {number}")).await?;
            share(&mut friend, (true, true, true)).await?;
            add_one(&friend, &product).await?;
            rated(&friend, &product, date(2026, 5, 1), "4", "Fig").await?;
        }
        queries.store(0, Ordering::Relaxed);
        assert_eq!(shown(&app, &me, &product).await.len(), size);
        counts.push(queries.load(Ordering::Relaxed));
    }
    println!("queries: {counts:?}");
    assert!(counts[0] > 0);
    assert_eq!(counts[0], counts[1]);
    Ok(())
}

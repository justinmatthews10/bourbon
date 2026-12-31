//! What "you want", "new to you" and "both own" mean, on every page about a friend.

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use app::friends::compare::{self, Counts, Mark, Overlap};
use app::friends::profile::profile;
use app::friends::{friend, friends};
use app::models::ShelfState::{Owned, Tasted, Wishlist};
use app::models::{BottleStatus, Product, ProductStatus, ShelfState, User};
use app::stash::{bottles, shelf};
use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use serde_json::{Value, json};

use common::friends::{befriend, share};
use common::{add_one, bourbon, put_on_shelf, suggested_by};

async fn two_friends() -> laravel::Result<(User, User)> {
    let (me, other) = (User::factory().create().await?, User::factory().create().await?);
    befriend(&other, &me).await?;
    Ok((me, other))
}

/// A whiskey for every state on their shelf together with every state on mine, named after both.
async fn every_combination(me: &User, other: &User) -> laravel::Result<()> {
    let states = [Some(Owned), Some(Tasted), Some(Wishlist), None];
    for theirs in states {
        for mine in states {
            let whiskey = bourbon(&format!("{} {}", word(theirs), word(mine))).await?;
            put_on_shelf(other, &whiskey, theirs).await?;
            put_on_shelf(me, &whiskey, mine).await?;
        }
    }
    Ok(())
}

fn word(state: Option<ShelfState>) -> &'static str {
    match state {
        Some(Owned) => "Owned",
        Some(Tasted) => "Tasted",
        Some(Wishlist) => "Wanted",
        None => "Absent",
    }
}

/// By name.
async fn names(me: &User, other: &User, overlap: Overlap) -> laravel::Result<Vec<String>> {
    let friend = friend(me, other.id).await?;
    let found = Product::query().filter(overlap.between(me, &friend));
    found.order_by(Product::name).pluck(Product::name).await
}

async fn counted(me: &User, other: &User) -> laravel::Result<Option<Counts>> {
    let counts = compare::counts(me, &friends(me).await?).await?;
    Ok(counts.get(&other.id).copied())
}

#[laravel::test]
async fn story_8_7_one_meaning_for_what_we_have_in_common(_app: Application) -> laravel::Result<()> {
    let (me, other) = two_friends().await?;
    every_combination(&me, &other).await?;
    // Someone else's shelf changes nothing.
    let third = User::factory().create().await?;
    befriend(&third, &me).await?;
    every_combination(&third, &User::factory().create().await?).await?;

    // Theirs first, then mine.
    assert_eq!(names(&me, &other, Overlap::Want).await?, ["Owned Wanted"]);
    assert_eq!(
        names(&me, &other, Overlap::New).await?,
        ["Owned Absent", "Tasted Absent"]
    );
    assert_eq!(names(&me, &other, Overlap::Both).await?, ["Owned Owned"]);
    let expected = Counts {
        owned: 4,
        tasted: 4,
        want: 1,
        new: 2,
        both: 1,
    };
    assert_eq!(counted(&me, &other).await?, Some(expected));
    Ok(())
}

#[laravel::test]
async fn sec_8_7_a_private_stash_has_nothing_to_compare(_app: Application) -> laravel::Result<()> {
    let (me, mut other) = two_friends().await?;
    every_combination(&me, &other).await?;
    share(&mut other, (false, true, true)).await?;
    for overlap in [Overlap::Want, Overlap::New, Overlap::Both] {
        assert!(names(&me, &other, overlap).await?.is_empty(), "{overlap:?}");
    }
    assert_eq!(counted(&me, &other).await?, None);

    // The wishlist's switch has nothing to do with it.
    share(&mut other, (true, false, false)).await?;
    assert_eq!(names(&me, &other, Overlap::Want).await?.len(), 1);
    assert_eq!(counted(&me, &other).await?.map(|counts| counts.new), Some(2));
    Ok(())
}

#[laravel::test]
async fn sec_8_7_unapproved_and_finished_never_count_as_owned(_app: Application) -> laravel::Result<()> {
    let (me, other) = two_friends().await?;
    let hidden = create!(Product::factory() { name: "Hidden", status: ProductStatus::Draft }).await?;
    suggested_by(&other, &hidden).await?;
    add_one(&other, &hidden).await?;
    let gone = bourbon("Gone").await?;
    let bottle = add_one(&other, &gone).await?;
    bottles::finish(&other, bottle.id, BottleStatus::Sealed, date(2026, 5, 1)).await?;
    shelf::put_on_wishlist(&me, gone.id, None).await?;

    for overlap in [Overlap::Want, Overlap::New, Overlap::Both] {
        assert!(names(&me, &other, overlap).await?.is_empty(), "{overlap:?}");
    }
    let expected = Counts {
        tasted: 1,
        ..Counts::default()
    };
    assert_eq!(counted(&me, &other).await?, Some(expected));
    Ok(())
}

#[laravel::test]
async fn story_8_7_marks_say_what_i_have(_app: Application) -> laravel::Result<()> {
    let (me, other) = two_friends().await?;
    let mut ids = Vec::new();
    for (name, state) in [
        ("A", Some(Owned)),
        ("B", Some(Tasted)),
        ("C", Some(Wishlist)),
        ("D", None),
    ] {
        let whiskey = bourbon(name).await?;
        put_on_shelf(&me, &whiskey, state).await?;
        put_on_shelf(&other, &whiskey, Some(Owned)).await?;
        ids.push(whiskey.id);
    }
    let marks = compare::marks(&me, &ids).await?;
    assert_eq!(marks.len(), 2);
    assert_eq!(
        (marks.get(&ids[0]), marks.get(&ids[2])),
        (Some(&Mark::Own), Some(&Mark::Want))
    );
    assert!(compare::marks(&me, &ids[1..2]).await?.is_empty());
    assert!(compare::marks(&me, &[]).await?.is_empty());
    Ok(())
}

#[laravel::test]
async fn story_8_7_counting_for_many_friends_is_one_query(_app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let whiskey = bourbon("Zinc Heron").await?;
    let asked = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&asked);
    db::listen(move |_| {
        counter.fetch_add(1, Ordering::Relaxed);
    });
    for place in 0..12 {
        let friend = User::factory().create().await?;
        befriend(&friend, &me).await?;
        if place % 2 == 0 {
            add_one(&friend, &whiskey).await?;
        }
        let everyone = friends(&me).await?;
        asked.store(0, Ordering::Relaxed);
        let counts = compare::counts(&me, &everyone).await?;
        assert_eq!((counts.len(), asked.load(Ordering::Relaxed)), (place + 1, 1));
        // Someone with an empty shelf is there too.
        assert_eq!(counts[&friend.id].new, i64::from(place % 2 == 0));
    }
    Ok(())
}

#[laravel::test]
async fn sec_8_10_the_top_of_a_friends_page_follows_the_switches(_app: Application) -> laravel::Result<()> {
    let (me, mut other) = two_friends().await?;
    every_combination(&me, &other).await?;
    let (all, wished) = (json!({ "owned": 4, "tasted": 4 }), json!(4));
    for (stash, wishlist) in [(true, true), (true, false), (false, true), (false, false)] {
        share(&mut other, (stash, wishlist, true)).await?;
        let top = serde_json::to_value(profile(&me, &friend(&me, other.id).await?).await?)?;
        assert_eq!(top["shares"], json!({ "stash": stash, "wishlist": wishlist }));
        assert_eq!(top["counts"], if stash { all.clone() } else { Value::Null });
        assert_eq!(top["wished"], if wishlist { wished.clone() } else { Value::Null });
        assert!(top["shown"].is_string());
    }
    Ok(())
}

/// The preview is the only page that shows someone as their own friend.
#[laravel::test]
async fn sec_8_9_the_preview_is_only_ever_about_me(app: Application) -> laravel::Result<()> {
    app.get("/friends/preview").await.assert_redirect_to("/login");
    let (me, other) = two_friends().await?;
    app.get(format!("/friends/preview?friend={}", other.id))
        .acting_as(&me)
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_inertia()
        .component("Friends/Preview")
        .equals("profile.friend.id", me.id)
        .equals("profile.shown", Value::Null);
    Ok(())
}

#[laravel::test]
async fn story_8_9_new_pages_are_there_and_never_kept(app: Application) -> laravel::Result<()> {
    let (me, other) = two_friends().await?;
    for (path, component) in [
        ("/friends/news".to_owned(), "Friends/News"),
        ("/friends/sharing".to_owned(), "Friends/Sharing"),
        (format!("/friends/{}/stats", other.id), "Friends/Stats"),
        (format!("/friends/{}/together", other.id), "Friends/Together"),
    ] {
        app.get(&path).await.assert_redirect_to("/login");
        app.get(&path)
            .acting_as(&me)
            .await
            .assert_ok()
            .assert_header("cache-control", "no-store")
            .assert_inertia()
            .component(component);
    }
    Ok(())
}

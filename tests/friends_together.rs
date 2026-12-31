//! Story 8.11: what the person and one friend have for each other.

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use app::models::ShelfState::{Owned, Tasted, Wishlist};
use app::models::{BottleStatus, Product, ProductStatus, ShelfEntry, ShelfState, User};
use app::stash::{NewBottles, bottles};
use laravel::db;
use laravel::model::update;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::civil::{Date, date};
use serde_json::{Value, json};

use common::analytics::rated;
use common::friends::{befriend, share};
use common::{add_bottles, add_one, bourbon, put_on_shelf, remove, send};

const DAY: Date = date(2026, 5, 1);
const LISTS: [&str; 4] = ["you_want", "they_want", "both_rated", "favorites"];

async fn two_friends() -> laravel::Result<(User, User)> {
    let (me, robin) = (User::factory().create().await?, User::factory().create().await?);
    befriend(&me, &robin).await?;
    Ok((me, robin))
}

/// A whiskey in this state on their shelf and on mine, with the ratings of both.
async fn between(
    (me, robin): (&User, &User),
    name: &str,
    theirs: (Option<ShelfState>, Option<&str>),
    mine: (Option<ShelfState>, Option<&str>),
) -> laravel::Result<Product> {
    let whiskey = bourbon(name).await?;
    for (person, (state, stars)) in [(robin, theirs), (me, mine)] {
        put_on_shelf(person, &whiskey, state).await?;
        if let Some(stars) = stars {
            rated(person, &whiskey, stars, DAY).await?;
        }
    }
    Ok(whiskey)
}

struct Shown(Value);

impl Shown {
    fn names(&self, list: &str) -> Vec<&str> {
        let whiskeys = self.0[list]["whiskeys"].as_array().into_iter().flatten();
        whiskeys.filter_map(|line| line["product"]["name"].as_str()).collect()
    }

    /// The first line, without the whiskey itself.
    fn facts(&self, list: &str) -> Value {
        let mut line = self.0[list]["whiskeys"][0].clone();
        line.as_object_mut().map(|line| line.remove("product"));
        line
    }

    fn more(&self, list: &str) -> &Value {
        &self.0[list]["more"]
    }

    /// Those that are there at all.
    fn lists(&self) -> Vec<&str> {
        LISTS.into_iter().filter(|list| !self.0[*list].is_null()).collect()
    }
}

async fn shown(app: &Application, me: &User, robin: &User) -> Shown {
    let mut lists = json!({});
    let page = app
        .get(format!("/friends/{}/together", robin.id))
        .acting_as(me)
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_inertia();
    let mut page = page.component("Friends/Together");
    for list in LISTS {
        page = page.satisfies(list, |value: Value| {
            lists[list] = value;
            true
        });
    }
    Shown(lists)
}

#[laravel::test]
async fn story_8_11_four_lists(app: Application) -> laravel::Result<()> {
    let (me, robin) = two_friends().await?;
    let us = (&me, &robin);
    // Every state on their shelf with every state on mine, all of them with 5 stars of theirs.
    let states = [
        ("Owned", Some(Owned)),
        ("Tasted", Some(Tasted)),
        ("Wanted", Some(Wishlist)),
        ("Absent", None),
    ];
    for (theirs, their_state) in states {
        for (mine, my_state) in states {
            let name = format!("{theirs} {mine}");
            between(us, &name, (their_state, Some("5")), (my_state, None)).await?;
        }
    }
    // Theirs first, then mine.
    let lists = shown(&app, &me, &robin).await;
    assert_eq!(lists.names("you_want"), ["Owned Wanted"]);
    assert_eq!(lists.facts("you_want"), json!({ "sealed": 1, "open": 0, "stars": "5" }));
    assert_eq!(lists.names("they_want"), ["Wanted Owned"]);
    // It says how many I have, and nothing of their rating.
    assert_eq!(
        lists.facts("they_want"),
        json!({ "sealed": 1, "open": 0, "stars": null })
    );
    assert_eq!(lists.names("favorites"), ["Owned Absent", "Tasted Absent"]);
    assert_eq!(lists.facts("favorites"), json!({ "stars": "5" }));
    assert!(lists.names("both_rated").is_empty());
    for list in LISTS {
        assert_eq!(lists.more(list), &json!(0), "{list}");
    }
    Ok(())
}

#[laravel::test]
async fn story_8_11_latest_ratings_of_4_and_up_are_favorites(app: Application) -> laravel::Result<()> {
    let (me, robin) = two_friends().await?;
    let us = (&me, &robin);
    for (name, stars) in [("Zinc", "4.5"), ("Four", "4"), ("Below", "3.5"), ("Amber", "4.5")] {
        between(us, name, (Some(Tasted), Some(stars)), (None, None)).await?;
    }
    between(us, "Unrated", (Some(Owned), None), (None, None)).await?;
    let better = between(us, "Better", (Some(Owned), Some("2")), (None, None)).await?;
    rated(&robin, &better, "5", DAY).await?;
    let worse = between(us, "Worse", (Some(Owned), Some("5")), (None, None)).await?;
    rated(&robin, &worse, "3.5", date(2026, 5, 2)).await?;
    // I rated it, and it's still not on my shelf.
    between(us, "Mine", (Some(Tasted), Some("4")), (None, Some("1"))).await?;

    let lists = shown(&app, &me, &robin).await;
    assert_eq!(lists.names("favorites"), ["Better", "Amber", "Zinc", "Four", "Mine"]);
    Ok(())
}

#[laravel::test]
async fn story_8_11_furthest_apart_first(app: Application) -> laravel::Result<()> {
    let (me, robin) = two_friends().await?;
    let us = (&me, &robin);
    let had = Some(Tasted);
    between(us, "Same Zinc", (had, Some("4")), (had, Some("4"))).await?;
    between(us, "Same Amber", (had, Some("2")), (had, Some("2"))).await?;
    between(us, "I Like It", (had, Some("3.5")), (Some(Owned), Some("4.5"))).await?;
    between(us, "They Like It", (Some(Owned), Some("4.5")), (had, Some("3.5"))).await?;
    // The latest of each counts: 5 and 5 were closest once, and are furthest apart now.
    let changed = between(us, "Zigzag", (had, Some("5")), (had, Some("5"))).await?;
    rated(&me, &changed, "1.5", DAY).await?;
    rated(&me, &changed, "5", date(2026, 4, 30)).await?;
    // Mine counts wherever the whiskey is on my shelf now. Theirs only while it's on show.
    between(us, "I Want More", (had, Some("5")), (Some(Wishlist), Some("3"))).await?;
    between(us, "They Want More", (Some(Wishlist), Some("5")), (had, Some("1"))).await?;
    between(us, "Only Mine", (had, None), (had, Some("1"))).await?;
    between(us, "Only Theirs", (had, Some("1")), (had, None)).await?;

    let lists = shown(&app, &me, &robin).await;
    assert_eq!(
        lists.names("both_rated"),
        [
            "Zigzag",
            "I Want More",
            "I Like It",
            "They Like It",
            "Same Amber",
            "Same Zinc"
        ]
    );
    assert_eq!(lists.facts("both_rated"), json!({ "mine": "1.5", "theirs": "5" }));
    Ok(())
}

#[laravel::test]
async fn story_8_11_only_bottles_i_still_have(app: Application) -> laravel::Result<()> {
    let (me, robin) = two_friends().await?;
    let us = (&me, &robin);
    let wanted = between(us, "Zinc Heron", (Some(Wishlist), None), (None, None)).await?;
    let three = NewBottles {
        count: 3,
        ..NewBottles::default()
    };
    let mine = add_bottles(&me, &wanted, &three).await?;
    bottles::open(&me, mine[0].id, DAY).await?;
    bottles::finish(&me, mine[1].id, BottleStatus::Sealed, DAY).await?;
    let counts = |sealed, open| json!({ "sealed": sealed, "open": open, "stars": null });
    assert_eq!(shown(&app, &me, &robin).await.facts("they_want"), counts(1, 1));

    // The open one is enough.
    remove(&me, &mine[2]).await?;
    assert_eq!(shown(&app, &me, &robin).await.facts("they_want"), counts(0, 1));

    // Only finished ones left.
    bottles::finish(&me, mine[0].id, BottleStatus::Open, DAY).await?;
    assert!(shown(&app, &me, &robin).await.names("they_want").is_empty());

    // Their finished bottles never count either.
    let theirs = between(us, "Tin Weathervane", (None, None), (Some(Wishlist), None)).await?;
    let bottle = add_one(&robin, &theirs).await?;
    add_one(&robin, &theirs).await?;
    bottles::finish(&robin, bottle.id, BottleStatus::Sealed, DAY).await?;
    assert_eq!(shown(&app, &me, &robin).await.facts("you_want"), counts(1, 0));
    Ok(())
}

#[laravel::test]
async fn sec_8_11_lists_follow_the_switches(app: Application) -> laravel::Result<()> {
    let (me, mut robin) = two_friends().await?;
    let us = (&me, &robin);
    between(us, "You Want", (Some(Owned), None), (Some(Wishlist), None)).await?;
    between(us, "They Want", (Some(Wishlist), Some("0.5")), (Some(Owned), Some("5"))).await?;
    between(us, "Both", (Some(Tasted), Some("4")), (Some(Tasted), Some("2"))).await?;
    between(us, "Favorite", (Some(Tasted), Some("4")), (None, None)).await?;
    for (switches, there) in [
        ((true, true, false), &LISTS[..]),
        ((true, false, true), &["you_want", "both_rated", "favorites"]),
        ((false, true, true), &["they_want"]),
        ((false, false, false), &[]),
    ] {
        share(&mut robin, switches).await?;
        let lists = shown(&app, &me, &robin).await;
        assert_eq!(lists.lists(), there, "{switches:?}");
        for list in there {
            assert_eq!(lists.names(list).len(), 1, "{list} with {switches:?}");
        }
        let text = lists.0.to_string();
        assert!(!text.contains("0.5"), "a rating of what they only want: {switches:?}");
        for (name, list) in [
            ("You Want", "you_want"),
            ("They Want", "they_want"),
            ("Both", "both_rated"),
        ] {
            assert_eq!(text.contains(name), there.contains(&list), "{name} with {switches:?}");
        }
    }
    Ok(())
}

#[laravel::test]
async fn sec_8_11_unapproved_whiskeys_are_in_no_list(app: Application) -> laravel::Result<()> {
    let (me, robin) = two_friends().await?;
    let us = (&me, &robin);
    for (name, theirs, mine) in [
        ("A", Some(Owned), Some(Wishlist)),
        ("B", Some(Wishlist), Some(Owned)),
        ("C", Some(Tasted), None),
    ] {
        let mut whiskey = between(us, name, (theirs, Some("5")), (mine, Some("1"))).await?;
        update!(whiskey {
            status: ProductStatus::Draft
        })
        .await?;
    }
    let lists = shown(&app, &me, &robin).await;
    for list in LISTS {
        assert!(lists.names(list).is_empty(), "{list}");
    }
    Ok(())
}

#[laravel::test]
async fn story_8_11_long_lists_say_how_many_more(app: Application) -> laravel::Result<()> {
    let (me, robin) = two_friends().await?;
    let us = (&me, &robin);
    let had = Some(Tasted);
    // One at a time over the limit.
    for number in 1..=6 {
        for (kind, theirs, mine) in [
            ("Want", (Some(Owned), None), (Some(Wishlist), None)),
            ("Have", (Some(Wishlist), None), (Some(Owned), None)),
            ("Good", (had, Some("4")), (None, None)),
        ] {
            between(us, &format!("{kind} {number}"), theirs, mine).await?;
        }
        if number >= 5 {
            let lists = shown(&app, &me, &robin).await;
            for (list, kind) in [("you_want", "Want"), ("they_want", "Have"), ("favorites", "Good")] {
                let first: Vec<_> = (1..=5).map(|place| format!("{kind} {place}")).collect();
                assert_eq!(lists.names(list), first);
                assert_eq!(lists.more(list), &json!(number - 5), "{list}");
            }
        }
    }
    for number in 10..=22 {
        between(us, &format!("Both {number}"), (had, Some("4")), (had, Some("4"))).await?;
        if number == 19 {
            assert_eq!(shown(&app, &me, &robin).await.more("both_rated"), &json!(0));
        }
    }
    let lists = shown(&app, &me, &robin).await;
    let first: Vec<_> = (10..=19).map(|place| format!("Both {place}")).collect();
    assert_eq!(lists.names("both_rated"), first);
    assert_eq!(lists.more("both_rated"), &json!(3));
    Ok(())
}

#[laravel::test]
async fn story_8_11_big_shelves_take_no_more_queries(app: Application) -> laravel::Result<()> {
    let (me, robin) = two_friends().await?;
    let asked = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&asked);
    db::listen(move |_| {
        counter.fetch_add(1, Ordering::Relaxed);
    });
    let mut counts = Vec::new();
    for round in 0..3 {
        for number in 0..round * 6 + 1 {
            for (kind, theirs, mine) in [
                ("Want", (Some(Owned), Some("5")), (Some(Wishlist), Some("3"))),
                ("Have", (Some(Wishlist), None), (Some(Owned), None)),
                ("Good", (Some(Tasted), Some("4")), (None, None)),
            ] {
                between((&me, &robin), &format!("{kind} {round} {number}"), theirs, mine).await?;
            }
        }
        for part in ["together", "stats"] {
            asked.store(0, Ordering::Relaxed);
            app.get(format!("/friends/{}/{part}", robin.id))
                .acting_as(&me)
                .await
                .assert_ok();
            counts.push(asked.load(Ordering::Relaxed));
        }
    }
    assert!(counts[0] > 0 && counts[1] > 0);
    assert_eq!((counts[2], counts[3]), (counts[0], counts[1]));
    assert_eq!((counts[4], counts[5]), (counts[0], counts[1]));
    Ok(())
}

#[laravel::test]
async fn story_8_11_adding_a_favorite_stays_and_moves_it(app: Application) -> laravel::Result<()> {
    let (me, robin) = two_friends().await?;
    let whiskey = between((&me, &robin), "Zinc Heron", (Some(Owned), Some("4.5")), (None, None)).await?;
    assert_eq!(shown(&app, &me, &robin).await.names("favorites"), ["Zinc Heron"]);

    let page = format!("/friends/{}/together", robin.id);
    let form = json!({ "shown": "", "state": "wishlist", "stay": "true" });
    send(
        &app,
        &me,
        ("POST", &format!("/catalog/{}/shelf", whiskey.id)),
        &page,
        form,
    )
    .await
    .assert_redirect_to(&page);
    let entry = ShelfEntry::query().filter(ShelfEntry::user_id.eq(me.id));
    assert_eq!(entry.first_or_fail().await?.state, Wishlist);
    let lists = shown(&app, &me, &robin).await;
    assert!(lists.names("favorites").is_empty());
    assert_eq!(lists.names("you_want"), ["Zinc Heron"]);
    Ok(())
}

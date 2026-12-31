//! What friends did lately (story 8.5), and when there's something new.

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use app::friends::{feed, friends};
use app::models::ShelfState::{Owned, Tasted, Wishlist};
use app::models::{BottleStatus, Product, ProductStatus, Tasting, User};
use app::stash::{NewBottles, bottles, shelf};
use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, date};
use serde_json::{Value, json};

use common::friends::{befriend, share};
use common::{add_bottles, add_one, admin, bourbon, put_on_shelf, remove, submit, suggested_by, version};

const DAY: Date = date(2026, 5, 20);

fn at(time: &str) -> laravel::Result<Timestamp> {
    Ok(time.parse()?)
}

/// Me, and Sam, who is my friend. It's noon on `DAY`.
async fn me_and_sam(app: &Application) -> laravel::Result<(User, User)> {
    app.travel_to(at("2026-05-20T12:00:00Z")?);
    let me = User::factory().create().await?;
    Ok((me.clone(), friend_of(&me, "Sam").await?))
}

async fn friend_of(me: &User, name: &str) -> laravel::Result<User> {
    let friend = create!(User::factory() { name: name }).await?;
    befriend(&friend, me).await?;
    Ok(friend)
}

async fn rate(person: &User, product: &Product, stars: &str, tasted_on: Date) -> laravel::Result<Tasting> {
    let tasting = create!(Tasting {
        user: person,
        product: product,
        tasted_on: tasted_on,
        stars: stars.parse::<Decimal>()?
    })
    .await?;
    shelf::settle(person, product.id).await?;
    Ok(tasting)
}

fn several(count: u8) -> NewBottles {
    NewBottles {
        count,
        ..NewBottles::default()
    }
}

async fn feed_of(me: &User, page: u64) -> laravel::Result<Value> {
    Ok(serde_json::to_value(feed::page(me, &friends(me).await?, page).await?)?)
}

/// The lines of a page as short sentences.
async fn told(me: &User) -> laravel::Result<Vec<String>> {
    let feed = feed_of(me, 1).await?;
    Ok(feed["lines"].as_array().into_iter().flatten().map(sentence).collect())
}

fn sentence(line: &Value) -> String {
    let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
    let all: Vec<_> = line["whiskeys"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|whiskey| text(&whiskey["name"]))
        .collect();
    let (one, all) = (text(&line["whiskey"]["name"]), all.join(", "));
    let did = match line["kind"].as_str() {
        Some("rated") => match line["tasted_on"].as_str() {
            Some(day) => format!("rated {one} {} on {day}", text(&line["stars"])),
            None => format!("rated {one} {}", text(&line["stars"])),
        },
        Some("added") => format!("added {}: {all}", line["bottles"]),
        Some("wished") => format!("wants {all}"),
        Some("found") => format!("found {one}"),
        other => format!("{other:?}"),
    };
    format!("{} {} {did}", text(&line["day"]), text(&line["friend"]["name"]))
}

/// Whether the dot shows on a page that isn't Friends.
async fn dot(app: &Application, person: &User) -> bool {
    let mut news = false;
    app.get("/shelf")
        .acting_as(person)
        .await
        .assert_ok()
        .assert_inertia()
        .satisfies("friends_news", |shown: bool| {
            news = shown;
            true
        });
    news
}

#[laravel::test]
async fn story_8_5_shows_what_friends_did_newest_first(app: Application) -> laravel::Result<()> {
    let (me, sam) = me_and_sam(&app).await?;
    let kim = friend_of(&me, "Kim").await?;
    let (heron, moth) = (bourbon("Zinc Heron").await?, bourbon("Lantern Moth").await?);
    let rating = rate(&sam, &heron, "4", DAY).await?;
    app.travel(1.minute());
    add_one(&kim, &moth).await?;
    app.travel(1.minute());
    shelf::put_on_wishlist(&sam, moth.id, None).await?;
    app.travel(1.minute());
    rate(&kim, &heron, "3.5", date(2026, 5, 3)).await?;
    // Mine, a stranger's, and a state nobody rated: none of it is news.
    add_one(&me, &heron).await?;
    rate(&me, &heron, "1", DAY).await?;
    shelf::put_on_wishlist(&me, moth.id, None).await?;
    add_one(&User::factory().create().await?, &heron).await?;
    shelf::mark_tasted(&sam, bourbon("Tin Crane").await?.id, None).await?;

    assert_eq!(
        told(&me).await?,
        [
            "2026-05-20 Kim rated Zinc Heron 3.5 on 2026-05-03",
            "2026-05-20 Sam wants Lantern Moth",
            "2026-05-20 Kim added 1: Lantern Moth",
            "2026-05-20 Sam rated Zinc Heron 4",
        ]
    );
    let last = json!({
        "key": format!("rated-{}", rating.id),
        "friend": { "id": sam.id, "name": "Sam", "username": null },
        "day": "2026-05-20",
        "kind": "rated",
        "whiskey": { "id": heron.id, "name": "Zinc Heron" },
        "stars": "4",
        "tasted_on": null,
    });
    app.get("/friends/news")
        .acting_as(&me)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("feed.lines.3", last)
        .equals("feed.page", 1)
        .equals("feed.last_page", 1);
    Ok(())
}

#[laravel::test]
async fn story_8_5_groups_a_day_of_bottles(app: Application) -> laravel::Result<()> {
    let (me, sam) = me_and_sam(&app).await?;
    let kim = friend_of(&me, "Kim").await?;
    let (heron, moth) = (bourbon("Zinc Heron").await?, bourbon("Lantern Moth").await?);
    app.travel_to(at("2026-05-19T23:59:59.999999Z")?);
    add_one(&sam, &heron).await?;
    shelf::put_on_wishlist(&sam, bourbon("Tin Crane").await?.id, None).await?;
    app.travel_to(at("2026-05-20T00:00:00Z")?);
    add_bottles(&sam, &heron, &several(20)).await?;
    shelf::put_on_wishlist(&sam, bourbon("Paper Fox").await?.id, None).await?;
    app.travel_to(at("2026-05-20T10:00:00Z")?);
    add_one(&kim, &heron).await?;
    app.travel_to(at("2026-05-20T23:59:59Z")?);
    add_bottles(&sam, &moth, &several(4)).await?;
    shelf::put_on_wishlist(&sam, bourbon("Brass Finch").await?.id, None).await?;

    let mut lines = told(&me).await?;
    // Two of Sam's lines have the same time.
    lines[..2].sort_unstable();
    lines[3..].sort_unstable();
    assert_eq!(
        lines,
        [
            "2026-05-20 Sam added 24: Lantern Moth, Zinc Heron",
            "2026-05-20 Sam wants Brass Finch, Paper Fox",
            "2026-05-20 Kim added 1: Zinc Heron",
            "2026-05-19 Sam added 1: Zinc Heron",
            "2026-05-19 Sam wants Tin Crane",
        ]
    );
    let feed = feed_of(&me, 1).await?;
    let mut keys: Vec<_> = feed["lines"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|line| line["key"].to_string())
        .collect();
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), 5);
    Ok(())
}

#[laravel::test]
async fn story_8_5_found_needs_shared_wishlist(app: Application) -> laravel::Result<()> {
    let (me, mut sam) = me_and_sam(&app).await?;
    let (heron, moth) = (bourbon("Zinc Heron").await?, bourbon("Lantern Moth").await?);
    for wanted in [&heron, &moth] {
        shelf::put_on_wishlist(&sam, wanted.id, None).await?;
    }
    let first = add_one(&sam, &heron).await?;
    app.travel(1.minute());
    let second = add_one(&sam, &heron).await?;
    app.travel(1.minute());
    add_one(&sam, &bourbon("Tin Crane").await?).await?;

    // The second bottle is an ordinary one.
    let found = [
        "2026-05-20 Sam added 2: Tin Crane, Zinc Heron",
        "2026-05-20 Sam found Zinc Heron",
        "2026-05-20 Sam wants Lantern Moth",
    ];
    assert_eq!(told(&me).await?, found);
    share(&mut sam, (true, false, false)).await?;
    assert_eq!(told(&me).await?, ["2026-05-20 Sam added 3: Tin Crane, Zinc Heron"]);
    share(&mut sam, (true, true, false)).await?;
    assert_eq!(told(&me).await?, found);

    // A finished bottle might as well not be there, so the other one is the first.
    bottles::finish(&sam, first.id, BottleStatus::Sealed, DAY).await?;
    let mut lines = told(&me).await?;
    lines.sort_unstable();
    assert_eq!(
        lines,
        [
            "2026-05-20 Sam added 1: Tin Crane",
            "2026-05-20 Sam found Zinc Heron",
            "2026-05-20 Sam wants Lantern Moth",
        ]
    );
    bottles::finish(&sam, second.id, BottleStatus::Sealed, DAY).await?;
    assert_eq!(
        told(&me).await?,
        ["2026-05-20 Sam added 1: Tin Crane", "2026-05-20 Sam wants Lantern Moth"]
    );
    Ok(())
}

#[laravel::test]
async fn story_8_5_undo_removes_the_line(app: Application) -> laravel::Result<()> {
    let (me, sam) = me_and_sam(&app).await?;
    let heron = bourbon("Zinc Heron").await?;
    shelf::put_on_wishlist(&sam, heron.id, None).await?;
    app.travel(1.day());
    let mut bottle = add_one(&sam, &heron).await?;
    assert_eq!(told(&me).await?, ["2026-05-21 Sam found Zinc Heron"]);

    // Changing it days later leaves it where it is.
    app.travel(3.days());
    update!(bottle { store: "Corner shop" }).await?;
    bottles::open(&sam, bottle.id, date(2026, 5, 24)).await?;
    assert_eq!(told(&me).await?, ["2026-05-21 Sam found Zinc Heron"]);
    assert_eq!(remove(&sam, &bottle).await?, Some(Wishlist));
    assert_eq!(told(&me).await?, ["2026-05-20 Sam wants Zinc Heron"]);
    shelf::take_off(&sam, heron.id, Wishlist).await?;
    assert!(told(&me).await?.is_empty());

    let mut rating = rate(&sam, &heron, "4", date(2026, 5, 24)).await?;
    app.travel(1.day());
    update!(rating {
        stars: "2.5".parse::<Decimal>()?,
        tasted_on: date(2026, 5, 1)
    })
    .await?;
    assert_eq!(told(&me).await?, ["2026-05-24 Sam rated Zinc Heron 2.5 on 2026-05-01"]);
    rating.delete().await?;
    assert!(told(&me).await?.is_empty());
    Ok(())
}

#[laravel::test]
async fn story_8_5_a_tasted_whiskey_moved_to_the_wishlist_is_no_news(app: Application) -> laravel::Result<()> {
    let (me, mut sam) = me_and_sam(&app).await?;
    let heron = bourbon("Zinc Heron").await?;
    rate(&sam, &heron, "4", DAY).await?;
    app.get("/friends").acting_as(&me).await.assert_ok();
    app.travel(2.days());
    shelf::put_on_wishlist(&sam, heron.id, Some(Tasted)).await?;

    assert!(!dot(&app, &me).await);
    let mut lines = told(&me).await?;
    lines.sort_unstable();
    assert_eq!(
        lines,
        ["2026-05-20 Sam rated Zinc Heron 4", "2026-05-20 Sam wants Zinc Heron"]
    );
    // With the wishlist private, nothing says it's on there. Not even an old rating.
    share(&mut sam, (true, false, false)).await?;
    assert!(told(&me).await?.is_empty());
    Ok(())
}

#[laravel::test]
async fn story_8_5_shows_the_last_90_days(app: Application) -> laravel::Result<()> {
    let (me, sam) = me_and_sam(&app).await?;
    for (time, name) in [
        ("2026-02-18T23:59:59.999999Z", "Too Old"),
        ("2026-02-19T00:00:00Z", "Just Right"),
    ] {
        app.travel_to(at(time)?);
        let product = bourbon(name).await?;
        add_one(&sam, &product).await?;
        rate(&sam, &product, "4", date(2026, 2, 1)).await?;
        shelf::put_on_wishlist(&sam, bourbon(&format!("{name} Two")).await?.id, None).await?;
    }

    // The whole 90th day back is in, so its lines don't lose bottles in the course of today.
    for time in ["2026-05-20T00:00:00Z", "2026-05-20T23:59:59Z"] {
        app.travel_to(at(time)?);
        let mut lines = told(&me).await?;
        lines.sort_unstable();
        assert_eq!(
            lines,
            [
                "2026-02-19 Sam added 1: Just Right",
                "2026-02-19 Sam rated Just Right 4 on 2026-02-01",
                "2026-02-19 Sam wants Just Right Two",
            ]
        );
        assert!(dot(&app, &me).await);
    }
    app.travel_to(at("2026-05-21T00:00:00Z")?);
    assert!(told(&me).await?.is_empty());
    assert!(!dot(&app, &me).await);
    Ok(())
}

#[laravel::test]
async fn story_8_5_a_merged_whiskey_goes_by_the_name_that_was_kept(app: Application) -> laravel::Result<()> {
    let (me, sam) = me_and_sam(&app).await?;
    let (gone, kept) = (bourbon("Zinc Heron Old Name").await?, bourbon("Zinc Heron").await?);
    add_one(&sam, &gone).await?;
    add_one(&sam, &kept).await?;
    app.travel(1.minute());
    rate(&sam, &gone, "4", DAY).await?;
    let form = json!({ "shown_version": version(&gone).await?, "shown_kept_version": version(&kept).await? });
    let path = format!("/admin/catalog/{}/merge/{}", gone.id, kept.id);
    submit(&app, &admin().await?, "POST", &path, &form)
        .await
        .assert_redirect_to(format!("/admin/catalog/{}", kept.id));

    assert_eq!(
        told(&me).await?,
        [
            "2026-05-20 Sam rated Zinc Heron 4",
            "2026-05-20 Sam added 2: Zinc Heron"
        ]
    );
    Ok(())
}

/// Every switch and everything a friend never sees: neither a line, nor a dot for it.
#[laravel::test]
async fn sec_friends_feed_and_dot_follow_the_same_rules(app: Application) -> laravel::Result<()> {
    let (me, mut sam) = me_and_sam(&app).await?;
    for (stash, wishlist, expected) in [
        (true, true, [true, true, true, true]),
        (true, false, [true, true, false, false]),
        (false, true, [false, false, true, false]),
        (false, false, [false; 4]),
    ] {
        share(&mut sam, (stash, wishlist, true)).await?;
        // A bottle, a rating, a wish, and a rating of something on the wishlist.
        for (number, shows) in expected.into_iter().enumerate() {
            let product = bourbon(&format!("Heron {stash} {wishlist} {number}")).await?;
            // On there since before, so that only the rating is new.
            let entered = laravel::now().timestamp();
            match number {
                0 => put_on_shelf(&sam, &product, Some(Owned)).await?,
                1 => drop(rate(&sam, &product, "4", DAY).await?),
                2 => put_on_shelf(&sam, &product, Some(Wishlist)).await?,
                _ => {
                    app.travel_to(at("2026-01-01T12:00:00Z")?);
                    put_on_shelf(&sam, &product, Some(Wishlist)).await?;
                    app.travel_to(entered);
                    rate(&sam, &product, "4", DAY).await?;
                }
            }
            let case = format!("stash {stash}, wishlist {wishlist}, {number}");
            assert_eq!(dot(&app, &me).await, shows, "{case}");
            assert_eq!(told(&me).await?.len(), usize::from(shows), "{case}");
            sam.bottles().delete().await?;
            sam.tastings().delete().await?;
            sam.shelf_entries().delete().await?;
        }
    }

    share(&mut sam, (true, true, true)).await?;
    let suggested = create!(Product::factory() { name: "Moonquartz", status: ProductStatus::Draft }).await?;
    suggested_by(&sam, &suggested).await?;
    add_one(&sam, &suggested).await?;
    rate(&sam, &suggested, "4", DAY).await?;
    let wanted = create!(Product::factory() { name: "Sunquartz", status: ProductStatus::Draft }).await?;
    suggested_by(&sam, &wanted).await?;
    shelf::put_on_wishlist(&sam, wanted.id, None).await?;
    let finished = add_one(&sam, &bourbon("Tin Crane").await?).await?;
    bottles::finish(&sam, finished.id, BottleStatus::Sealed, DAY).await?;
    assert!(told(&me).await?.is_empty());
    assert!(!dot(&app, &me).await);
    Ok(())
}

#[laravel::test]
async fn story_8_5_dot_until_opened(app: Application) -> laravel::Result<()> {
    let (me, sam) = me_and_sam(&app).await?;
    let kim = friend_of(&me, "Kim").await?;
    let loner = User::factory().create().await?;
    let heron = bourbon("Zinc Heron").await?;
    // Never opened Friends, but there's nothing to see there either. My own things aren't news to me.
    add_one(&me, &heron).await?;
    assert!(!dot(&app, &me).await && !dot(&app, &loner).await);

    add_one(&sam, &heron).await?;
    assert!(dot(&app, &me).await && !dot(&app, &loner).await);
    // `me` is still from before it was opened.
    app.get("/friends/news")
        .acting_as(&me)
        .await
        .assert_inertia()
        .equals("friends_news", false);
    assert!(!dot(&app, &me).await);
    assert!(!feed::any_new(&me).await?);
    // My own bottle is news to a friend, who hasn't opened it.
    assert!(dot(&app, &kim).await);

    app.travel(1.second());
    add_one(&kim, &heron).await?;
    assert!(dot(&app, &me).await);
    Ok(())
}

#[laravel::test]
async fn story_8_5_thirty_lines_a_page(app: Application) -> laravel::Result<()> {
    let (me, sam) = me_and_sam(&app).await?;
    let heron = bourbon("Zinc Heron").await?;
    let empty = json!({ "lines": [], "page": 1, "last_page": 1 });
    for page in [0, 1, 2, u64::MAX] {
        assert_eq!(feed_of(&me, page).await?, empty);
    }
    assert_eq!(feed_of(&User::factory().create().await?, 2).await?, empty);
    for number in 0..30 {
        app.travel(1.minute());
        let tasted_on = DAY.checked_sub(number.days())?;
        rate(&sam, &heron, "4", tasted_on).await?;
    }
    let shown = async |page| {
        let feed = feed_of(&me, page).await?;
        let lines = feed["lines"].as_array().map_or(0, Vec::len);
        Ok::<_, laravel::Error>((lines, feed["page"].as_u64(), feed["last_page"].as_u64()))
    };
    assert_eq!(shown(2).await?, (30, Some(1), Some(1)));

    app.travel(1.minute());
    rate(&sam, &heron, "5", DAY).await?;
    assert_eq!(shown(0).await?, (30, Some(1), Some(2)));
    assert_eq!(shown(1).await?, (30, Some(1), Some(2)));
    for page in [2, 3, u64::MAX] {
        assert_eq!(shown(page).await?, (1, Some(2), Some(2)));
    }
    assert_eq!(feed_of(&me, 1).await?["lines"][0]["stars"], "5");
    assert_eq!(feed_of(&me, 2).await?["lines"][0]["tasted_on"], Value::Null);
    Ok(())
}

#[laravel::test]
async fn story_8_5_many_friends_take_no_more_queries(app: Application) -> laravel::Result<()> {
    let queries = Arc::new(AtomicUsize::new(0));
    let counter = queries.clone();
    db::listen(move |_| {
        counter.fetch_add(1, Ordering::Relaxed);
    });
    let heron = bourbon("Zinc Heron").await?;
    let mut counts = Vec::new();
    for size in [1, 30] {
        let me = User::factory().create().await?;
        for number in 0..size {
            let friend = friend_of(&me, &format!("Friend {number}")).await?;
            add_one(&friend, &heron).await?;
        }
        for path in ["/shelf", "/friends", "/friends/news", "/friends/news?page=2"] {
            queries.store(0, Ordering::Relaxed);
            app.get(path).acting_as(&me).await.assert_ok();
            counts.push(queries.load(Ordering::Relaxed));
        }
        assert_eq!(told(&me).await?.len(), size);
    }
    println!("queries: {counts:?}");
    assert!(counts[0] > 0);
    assert_eq!(counts[..4], counts[4..]);
    Ok(())
}

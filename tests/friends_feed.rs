//! What friends did lately (stories 8.5 and 8.13), and when there's something new.

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use app::friends::{feed, friends};
use app::models::ShelfState::{Owned, Tasted, Wishlist};
use app::models::{BottleStatus, Friendship, Product, ProductStatus, Tasting, User};
use app::stash::{NewBottles, bottles, shelf};
use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, date};
use laravel::time::tz::TimeZone;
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
    Ok(serde_json::to_value(
        feed::page(me, &friends(me).await?, page, &TimeZone::UTC).await?,
    )?)
}

/// The lines of a page as short sentences.
async fn told(me: &User) -> laravel::Result<Vec<String>> {
    told_on(me, 1).await
}

async fn told_on(me: &User, page: u64) -> laravel::Result<Vec<String>> {
    let feed = feed_of(me, page).await?;
    Ok(feed["lines"].as_array().into_iter().flatten().map(sentence).collect())
}

fn sentence(line: &Value) -> String {
    let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
    let whiskey = |whiskey: &Value| {
        let mut words = text(&whiskey["product"]["name"]);
        if let Some(stars) = whiskey["stars"].as_str() {
            words += &format!(" {stars}");
        }
        if let Some(day) = whiskey["tasted_on"].as_str() {
            words += &format!(" on {day}");
        }
        words
    };
    let whiskeys: Vec<_> = line["whiskeys"].as_array().into_iter().flatten().map(whiskey).collect();
    let (day, friend, kind) = (text(&line["day"]), text(&line["friend"]["name"]), text(&line["kind"]));
    format!("{day} {friend} {kind} {}", whiskeys.join(", "))
}

fn keys(feed: &Value) -> Vec<String> {
    let lines = feed["lines"].as_array().into_iter().flatten();
    lines.map(|line| line["key"].to_string()).collect()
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
    rate(&sam, &heron, "4", DAY).await?;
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
            "2026-05-20 Sam wished Lantern Moth",
            "2026-05-20 Kim added Lantern Moth",
            "2026-05-20 Sam rated Zinc Heron 4",
        ]
    );
    app.get("/friends/news")
        .acting_as(&me)
        .await
        .assert_ok()
        .assert_inertia()
        .equals(
            "lines.3.friend",
            json!({ "id": sam.id, "name": "Sam", "username": null }),
        )
        .equals("lines.3.day", "2026-05-20")
        .equals("lines.3.kind", "rated")
        .equals("lines.3.whiskeys.0.product.id", heron.id)
        .equals("lines.3.whiskeys.0.stars", "4")
        .equals("lines.3.whiskeys.0.tasted_on", Value::Null)
        .equals("page", 1)
        .equals("last_page", 1);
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
            "2026-05-20 Sam added Lantern Moth, Zinc Heron",
            "2026-05-20 Sam wished Brass Finch, Paper Fox",
            "2026-05-20 Kim added Zinc Heron",
            "2026-05-19 Sam added Zinc Heron",
            "2026-05-19 Sam wished Tin Crane",
        ]
    );
    let mut keys = keys(&feed_of(&me, 1).await?);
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

    // The second bottle is part of the same find.
    let found = [
        "2026-05-20 Sam added Tin Crane",
        "2026-05-20 Sam found Zinc Heron",
        "2026-05-20 Sam wished Lantern Moth",
    ];
    assert_eq!(told(&me).await?, found);
    share(&mut sam, (true, false, false)).await?;
    assert_eq!(told(&me).await?, ["2026-05-20 Sam added Tin Crane, Zinc Heron"]);
    share(&mut sam, (true, true, false)).await?;
    assert_eq!(told(&me).await?, found);

    // A finished bottle might as well not be there, so the other one is the first.
    bottles::finish(&sam, first.id, BottleStatus::Sealed, DAY).await?;
    let mut lines = told(&me).await?;
    lines.sort_unstable();
    assert_eq!(
        lines,
        [
            "2026-05-20 Sam added Tin Crane",
            "2026-05-20 Sam found Zinc Heron",
            "2026-05-20 Sam wished Lantern Moth",
        ]
    );
    bottles::finish(&sam, second.id, BottleStatus::Sealed, DAY).await?;
    assert_eq!(
        told(&me).await?,
        ["2026-05-20 Sam added Tin Crane", "2026-05-20 Sam wished Lantern Moth"]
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
    assert_eq!(told(&me).await?, ["2026-05-20 Sam wished Zinc Heron"]);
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
        ["2026-05-20 Sam rated Zinc Heron 4", "2026-05-20 Sam wished Zinc Heron"]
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
        rate(&sam, &bourbon(&format!("{name} Three")).await?, "4", date(2026, 2, 1)).await?;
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
                "2026-02-19 Sam added Just Right",
                "2026-02-19 Sam rated Just Right Three 4 on 2026-02-01",
                "2026-02-19 Sam wished Just Right Two",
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

    assert_eq!(told(&me).await?, ["2026-05-20 Sam added Zinc Heron 4"]);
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
    assert!(!feed::any_new(&me, &TimeZone::UTC).await?);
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
    let empty = json!({ "lines": [], "page": 1, "last_page": 1 });
    for page in [0, 1, 2, u64::MAX] {
        assert_eq!(feed_of(&me, page).await?, empty);
    }
    assert_eq!(feed_of(&User::factory().create().await?, 2).await?, empty);
    for number in 0..30 {
        app.travel(1.minute());
        let tasted_on = DAY.checked_sub(number.days())?;
        rate(&sam, &bourbon(&format!("Heron {number}")).await?, "4", tasted_on).await?;
    }
    let shown = async |page| {
        let feed = feed_of(&me, page).await?;
        let lines = feed["lines"].as_array().map_or(0, Vec::len);
        Ok::<_, laravel::Error>((lines, feed["page"].as_u64(), feed["last_page"].as_u64()))
    };
    assert_eq!(shown(2).await?, (30, Some(1), Some(1)));

    app.travel(1.minute());
    rate(&sam, &bourbon("Zinc Heron").await?, "5", DAY).await?;
    assert_eq!(shown(0).await?, (30, Some(1), Some(2)));
    assert_eq!(shown(1).await?, (30, Some(1), Some(2)));
    for page in [2, 3, u64::MAX] {
        assert_eq!(shown(page).await?, (1, Some(2), Some(2)));
    }
    assert_eq!(feed_of(&me, 1).await?["lines"][0]["whiskeys"][0]["stars"], "5");
    assert_eq!(told_on(&me, 2).await?, ["2026-05-20 Sam rated Heron 0 4"]);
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

/// What `/friends` gets of it.
async fn latest(me: &User) -> laravel::Result<Value> {
    Ok(serde_json::to_value(
        feed::latest(me, &friends(me).await?, &TimeZone::UTC).await?,
    )?)
}

#[laravel::test]
async fn story_8_13_a_day_of_adding_is_one_line(app: Application) -> laravel::Result<()> {
    let (me, sam) = me_and_sam(&app).await?;
    let (heron, moth, crane) = (
        bourbon("Zinc Heron").await?,
        bourbon("Lantern Moth").await?,
        bourbon("Tin Crane").await?,
    );
    shelf::put_on_wishlist(&me, heron.id, None).await?;
    add_one(&me, &moth).await?;
    shelf::mark_tasted(&me, crane.id, None).await?;
    add_bottles(&sam, &heron, &several(3)).await?;
    let first = feed_of(&me, 1).await?;
    assert_eq!(told(&me).await?, ["2026-05-20 Sam added Zinc Heron"]);

    app.travel(1.minute());
    rate(&sam, &bourbon("Paper Fox").await?, "4", DAY).await?;
    app.travel(1.minute());
    for product in [&moth, &crane] {
        add_one(&sam, product).await?;
    }
    // It stands where the newest of it does, and it's still the same line.
    assert_eq!(
        told(&me).await?,
        [
            "2026-05-20 Sam added Lantern Moth, Tin Crane, Zinc Heron",
            "2026-05-20 Sam rated Paper Fox 4",
        ]
    );
    let now = feed_of(&me, 1).await?;
    assert_eq!(keys(&first)[0], keys(&now)[0]);

    // My own mark for each, and nothing that a friend never sees.
    let line = &now["lines"][0];
    let marks: Vec<_> = line["whiskeys"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|it| &it["mark"])
        .collect();
    assert_eq!(marks, [&json!("own"), &Value::Null, &json!("want")]);
    let fields = |value: &Value| {
        let mut names: Vec<_> = value
            .as_object()
            .into_iter()
            .flatten()
            .map(|(name, _)| name.clone())
            .collect();
        names.sort_unstable();
        names.join(" ")
    };
    assert_eq!(fields(&now), "last_page lines page");
    assert_eq!(fields(line), "day friend key kind whiskeys");
    assert_eq!(fields(&line["whiskeys"][0]), "mark product stars tasted_on");
    assert_eq!(
        fields(&line["whiskeys"][0]["product"]),
        "age_years availability brand id name photo_url proof review styles"
    );
    Ok(())
}

#[laravel::test]
async fn story_8_13_added_found_and_rated_are_one_line(app: Application) -> laravel::Result<()> {
    let (me, sam) = me_and_sam(&app).await?;
    let kim = friend_of(&me, "Kim").await?;
    let (heron, moth, crane, fox) = (
        bourbon("Zinc Heron").await?,
        bourbon("Lantern Moth").await?,
        bourbon("Tin Crane").await?,
        bourbon("Paper Fox").await?,
    );
    shelf::put_on_wishlist(&sam, heron.id, None).await?;
    // Rated before it was added, or after. The latest rating is by day tasted, then by which came last.
    rate(&sam, &heron, "3", date(2026, 5, 19)).await?;
    rate(&sam, &heron, "4.5", date(2026, 5, 19)).await?;
    rate(&sam, &heron, "1", date(2026, 5, 18)).await?;
    app.travel(1.minute());
    add_one(&sam, &heron).await?;
    add_one(&sam, &heron).await?;
    app.travel(1.minute());
    rate(&sam, &fox, "3", DAY).await?;
    rate(&sam, &fox, "2", DAY).await?;
    app.travel(1.minute());
    add_one(&sam, &moth).await?;
    add_one(&sam, &crane).await?;
    app.travel(1.minute());
    // Someone else's is another line, and so is a wish for something rated the same day.
    rate(&kim, &moth, "2.5", DAY).await?;
    app.travel(1.minute());
    shelf::put_on_wishlist(&kim, moth.id, Some(Tasted)).await?;
    shelf::put_on_wishlist(&kim, fox.id, None).await?;
    app.travel(1.minute());
    rate(&sam, &crane, "5", DAY).await?;

    let day = [
        "2026-05-20 Sam added Lantern Moth, Tin Crane 5",
        "2026-05-20 Sam rated Paper Fox 2",
        "2026-05-20 Sam found Zinc Heron 4.5 on 2026-05-19",
    ];
    let mut lines = told(&me).await?;
    // A whiskey that was tasted before it went on the wishlist keeps the time it came on the shelf.
    let kims: Vec<_> = lines
        .extract_if(.., |line| line.contains("Lantern Moth") && line.contains("Kim"))
        .collect();
    assert_eq!(
        kims,
        [
            "2026-05-20 Kim wished Lantern Moth, Paper Fox",
            "2026-05-20 Kim rated Lantern Moth 2.5"
        ]
    );
    assert_eq!(lines, day);

    // Another day is another line.
    app.travel_to(at("2026-05-21T00:00:00Z")?);
    rate(&sam, &moth, "4", date(2026, 5, 21)).await?;
    add_one(&sam, &heron).await?;
    let next = told(&me).await?;
    assert_eq!(next.len(), 7);
    assert_eq!(
        next[..2],
        ["2026-05-21 Sam added Zinc Heron", "2026-05-21 Sam rated Lantern Moth 4"]
    );
    assert_eq!(next[2], day[0]);
    Ok(())
}

#[laravel::test]
async fn story_8_13_undo_removes_the_part_or_the_line(app: Application) -> laravel::Result<()> {
    let (me, mut sam) = me_and_sam(&app).await?;
    let (heron, moth, crane) = (
        bourbon("Zinc Heron").await?,
        bourbon("Lantern Moth").await?,
        bourbon("Tin Crane").await?,
    );
    let mut added = Vec::new();
    for product in [&heron, &heron, &moth, &crane] {
        added.push(add_one(&sam, product).await?);
    }
    let rating = rate(&sam, &heron, "3", DAY).await?;
    let later = rate(&sam, &heron, "4", DAY).await?;
    let moths = rate(&sam, &moth, "5", DAY).await?;
    let all = ["2026-05-20 Sam added Lantern Moth 5, Tin Crane, Zinc Heron 4"];
    assert_eq!(told(&me).await?, all);

    // Each switch, both ways.
    share(&mut sam, (false, true, true)).await?;
    assert!(told(&me).await?.is_empty());
    share(&mut sam, (true, false, false)).await?;
    assert_eq!(told(&me).await?, all);

    // One of two bottles, and one of two ratings.
    remove(&sam, &added[0]).await?;
    assert_eq!(told(&me).await?, all);
    later.delete().await?;
    assert_eq!(
        told(&me).await?,
        ["2026-05-20 Sam added Lantern Moth 5, Tin Crane, Zinc Heron 3"]
    );
    rating.delete().await?;
    assert_eq!(
        told(&me).await?,
        ["2026-05-20 Sam added Lantern Moth 5, Tin Crane, Zinc Heron"]
    );
    remove(&sam, &added[1]).await?;
    assert_eq!(told(&me).await?, ["2026-05-20 Sam added Lantern Moth 5, Tin Crane"]);
    // What's left of one is its rating, which has its own line.
    remove(&sam, &added[2]).await?;
    let mut lines = told(&me).await?;
    lines.sort_unstable();
    assert_eq!(
        lines,
        ["2026-05-20 Sam added Tin Crane", "2026-05-20 Sam rated Lantern Moth 5"]
    );
    remove(&sam, &added[3]).await?;
    assert_eq!(told(&me).await?, ["2026-05-20 Sam rated Lantern Moth 5"]);
    moths.delete().await?;
    assert!(told(&me).await?.is_empty() && !dot(&app, &me).await);

    // Wishes, one by one.
    share(&mut sam, (true, true, false)).await?;
    for product in [&heron, &crane] {
        shelf::take_off(&sam, product.id, Tasted).await?;
        shelf::put_on_wishlist(&sam, product.id, None).await?;
    }
    assert_eq!(told(&me).await?, ["2026-05-20 Sam wished Tin Crane, Zinc Heron"]);
    shelf::take_off(&sam, heron.id, Wishlist).await?;
    assert_eq!(told(&me).await?, ["2026-05-20 Sam wished Tin Crane"]);

    // Not a friend anymore. Someone else's news stays.
    let kim = friend_of(&me, "Kim").await?;
    add_one(&kim, &heron).await?;
    assert_eq!(told(&me).await?.len(), 2);
    Friendship::query()
        .filter(Friendship::low_user_id.eq(sam.id) | Friendship::high_user_id.eq(sam.id))
        .delete()
        .await?;
    assert_eq!(told(&me).await?, ["2026-05-20 Kim added Zinc Heron"]);
    Ok(())
}

#[laravel::test]
async fn story_8_13_found_needs_shared_wishlist(app: Application) -> laravel::Result<()> {
    let (me, mut sam) = me_and_sam(&app).await?;
    let (heron, moth) = (bourbon("Zinc Heron").await?, bourbon("Lantern Moth").await?);
    shelf::put_on_wishlist(&sam, heron.id, None).await?;
    app.travel(1.day());
    add_one(&sam, &heron).await?;
    rate(&sam, &heron, "5", date(2026, 5, 21)).await?;
    app.travel(1.minute());
    add_one(&sam, &moth).await?;

    let found = ["2026-05-21 Sam added Lantern Moth", "2026-05-21 Sam found Zinc Heron 5"];
    assert_eq!(told(&me).await?, found);
    share(&mut sam, (true, false, true)).await?;
    assert_eq!(told(&me).await?, ["2026-05-21 Sam added Lantern Moth, Zinc Heron 5"]);
    // Not even between the lines.
    for data in [feed_of(&me, 1).await?, latest(&me).await?] {
        let data = data.to_string();
        assert!(!data.contains("found") && !data.contains("wish"), "{data}");
    }
    // With only the wishlist shared, finding it isn't news, and it's no wish anymore.
    share(&mut sam, (false, true, true)).await?;
    assert!(told(&me).await?.is_empty());
    share(&mut sam, (true, true, true)).await?;
    assert_eq!(told(&me).await?, found);
    Ok(())
}

#[laravel::test]
async fn story_8_13_dot_until_opened(app: Application) -> laravel::Result<()> {
    let (me, sam) = me_and_sam(&app).await?;
    let (heron, moth) = (bourbon("Zinc Heron").await?, bourbon("Lantern Moth").await?);
    add_one(&sam, &heron).await?;
    let before = keys(&feed_of(&me, 1).await?);
    for page in ["/friends", "/friends/news", "/friends/news?page=2"] {
        assert!(dot(&app, &me).await, "{page}");
        // Another page of friends doesn't show the news.
        app.get("/friends/find").acting_as(&me).await.assert_ok();
        assert!(dot(&app, &me).await, "{page}");
        app.get(page).acting_as(&me).await.assert_ok();
        assert!(!dot(&app, &me).await, "{page}");
        // Something new in a line that was read before.
        app.travel(1.second());
        rate(&sam, &heron, "4", DAY).await?;
    }
    assert_eq!(keys(&feed_of(&me, 1).await?), before);

    app.get("/friends/news").acting_as(&me).await.assert_ok();
    app.travel(1.second());
    let bottle = add_one(&sam, &moth).await?;
    assert!(dot(&app, &me).await);
    remove(&sam, &bottle).await?;
    // Undone before I looked: the line is as I read it, so there's no dot.
    assert!(!dot(&app, &me).await);
    assert_eq!(told(&me).await?, ["2026-05-20 Sam added Zinc Heron 4"]);
    Ok(())
}

#[laravel::test]
async fn story_8_13_pages_hold_every_line_once(app: Application) -> laravel::Result<()> {
    let (me, sam) = me_and_sam(&app).await?;
    let kim = friend_of(&me, "Kim").await?;
    // All at the very same moment. Kim's 40 bottles are one line, whatever page it's on.
    let mut expected = Vec::new();
    let mut names = Vec::new();
    for number in 10..50 {
        let product = bourbon(&format!("Heron {number}")).await?;
        rate(&sam, &product, "4", DAY).await?;
        add_one(&kim, &product).await?;
        expected.push(format!("2026-05-20 Sam rated Heron {number} 4"));
        names.push(format!("Heron {number}"));
    }
    let more = bourbon("Heron 50").await?;
    for person in [&sam, &kim] {
        shelf::put_on_wishlist(person, more.id, None).await?;
    }
    expected.push(format!("2026-05-20 Kim added {}", names.join(", ")));
    expected.push("2026-05-20 Kim wished Heron 50".to_owned());
    expected.push("2026-05-20 Sam wished Heron 50".to_owned());
    expected.sort_unstable();

    let (first, second) = (feed_of(&me, 1).await?, feed_of(&me, 2).await?);
    assert_eq!((keys(&first).len(), keys(&second).len()), (30, 13));
    let mut lines = told_on(&me, 1).await?;
    lines.extend(told_on(&me, 2).await?);
    lines.sort_unstable();
    assert_eq!(lines, expected);
    let mut all = [keys(&first), keys(&second)].concat();
    all.sort_unstable();
    all.dedup();
    assert_eq!(all.len(), 43);
    // Asked again, it's the same.
    assert_eq!((feed_of(&me, 1).await?, feed_of(&me, 2).await?), (first, second));
    Ok(())
}

#[laravel::test]
async fn story_8_13_friends_gets_the_first_three_lines(app: Application) -> laravel::Result<()> {
    let (me, sam) = me_and_sam(&app).await?;
    assert_eq!(latest(&me).await?, json!([]));
    for number in 1..=4 {
        rate(&sam, &bourbon(&format!("Heron {number}")).await?, "4", DAY).await?;
        let (latest, news) = (latest(&me).await?, feed_of(&me, 1).await?);
        let first = news["lines"].as_array().map(|lines| &lines[..number.min(3)]);
        assert_eq!(latest.as_array().map(Vec::as_slice), first);
        assert_eq!(news["lines"].as_array().map(Vec::len), Some(number));
    }
    Ok(())
}

#[laravel::test]
async fn story_8_13_many_friends_take_no_more_queries(app: Application) -> laravel::Result<()> {
    let queries = Arc::new(AtomicUsize::new(0));
    let counter = queries.clone();
    db::listen(move |_| {
        counter.fetch_add(1, Ordering::Relaxed);
    });
    let mut products = Vec::new();
    for number in 0..6 {
        products.push(bourbon(&format!("Heron {number}")).await?);
    }
    let mut counts = Vec::new();
    for (friends, whiskeys) in [(1, 1), (30, 6)] {
        let me = User::factory().create().await?;
        add_one(&me, &products[0]).await?;
        for number in 0..friends {
            let friend = friend_of(&me, &format!("Friend {number}")).await?;
            for product in &products[..whiskeys] {
                add_one(&friend, product).await?;
                rate(&friend, product, "4", DAY).await?;
            }
        }
        queries.store(0, Ordering::Relaxed);
        assert_eq!(told(&me).await?.len(), friends);
        assert_eq!(latest(&me).await?.as_array().map(Vec::len), Some(friends.min(3)));
        for path in ["/friends", "/friends/news"] {
            app.get(path).acting_as(&me).await.assert_ok();
        }
        counts.push(queries.load(Ordering::Relaxed));
    }
    assert!(counts[0] > 0);
    assert_eq!(counts[0], counts[1]);
    Ok(())
}

/// The days of the lines on a page, with what the browser says about where the person is.
async fn days_in(app: &Application, me: &User, path: &str, lines: &str, zone: Option<&str>) -> Vec<String> {
    let mut request = app.get(path).acting_as(me);
    if let Some(zone) = zone {
        request = request.cookie("time_zone", zone);
    }
    let mut days = Vec::new();
    request
        .await
        .assert_ok()
        .assert_inertia()
        .satisfies(lines, |lines: Vec<Value>| {
            days = lines
                .iter()
                .map(|line| line["day"].as_str().unwrap_or_default().to_owned())
                .collect();
            true
        });
    days
}

#[laravel::test]
async fn story_8_13_days_begin_where_the_person_is(app: Application) -> laravel::Result<()> {
    let (me, sam) = me_and_sam(&app).await?;
    // The evening of the 20th in New York, already the 21st in UTC, and then that night after midnight.
    for (time, name) in [
        ("2026-05-20T20:00:00Z", "Zinc Heron"),
        ("2026-05-21T01:00:00Z", "Lantern Moth"),
        ("2026-05-21T04:00:00Z", "Tin Crane"),
    ] {
        app.travel_to(at(time)?);
        add_one(&sam, &bourbon(name).await?).await?;
    }

    for (path, lines) in [("/friends/news", "lines"), ("/friends", "latest")] {
        for (zone, days) in [
            (Some("America/New_York"), ["2026-05-21", "2026-05-20"]),
            (None, ["2026-05-21", "2026-05-20"]),
            (Some("Mars/Olympus_Mons"), ["2026-05-21", "2026-05-20"]),
            (Some("Etc/Unknown"), ["2026-05-21", "2026-05-20"]),
        ] {
            assert_eq!(days_in(&app, &me, path, lines, zone).await, days, "{path} {zone:?}");
        }
        // All of it is one day there.
        assert_eq!(
            days_in(&app, &me, path, lines, Some("Asia/Calcutta")).await,
            ["2026-05-21"]
        );
    }
    let zone = TimeZone::get("America/New_York")?;
    let feed = serde_json::to_value(feed::page(&me, &friends(&me).await?, 1, &zone).await?)?;
    let lines: Vec<_> = feed["lines"].as_array().into_iter().flatten().map(sentence).collect();
    assert_eq!(
        lines,
        [
            "2026-05-21 Sam added Tin Crane",
            "2026-05-20 Sam added Lantern Moth, Zinc Heron"
        ]
    );
    Ok(())
}

#[laravel::test]
async fn story_8_13_days_are_right_across_a_clock_change(app: Application) -> laravel::Result<()> {
    let (me, sam) = me_and_sam(&app).await?;
    // Clocks in New York went forward on 8 March: before it a day begins at 5:00 UTC, after it at 4:00.
    for (time, name) in [
        ("2026-03-08T04:30:00Z", "Zinc Heron"),
        ("2026-03-09T04:30:00Z", "Tin Crane"),
    ] {
        app.travel_to(at(time)?);
        add_one(&sam, &bourbon(name).await?).await?;
    }
    app.travel_to(at("2026-03-10T12:00:00Z")?);
    let days = days_in(&app, &me, "/friends/news", "lines", Some("America/New_York")).await;
    assert_eq!(days, ["2026-03-09", "2026-03-07"]);
    Ok(())
}

#[laravel::test]
async fn story_8_13_the_dot_and_the_news_end_on_the_same_day(app: Application) -> laravel::Result<()> {
    let (me, sam) = me_and_sam(&app).await?;
    // In New York that's the evening of 18 February, 90 days before 19 May.
    app.travel_to(at("2026-02-19T02:00:00Z")?);
    add_one(&sam, &bourbon("Zinc Heron").await?).await?;

    for (time, shows) in [("2026-05-20T03:59:59Z", true), ("2026-05-20T04:00:00Z", false)] {
        app.travel_to(at(time)?);
        let page = app.get("/shelf").acting_as(&me).cookie("time_zone", "America/New_York");
        page.await.assert_ok().assert_inertia().equals("friends_news", shows);
        let days = days_in(&app, &me, "/friends/news", "lines", Some("America/New_York")).await;
        assert_eq!(days.is_empty(), !shows, "{time}");
    }
    Ok(())
}

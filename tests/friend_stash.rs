//! Story 8.4: a friend's profile and stash, and what they never tell.

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use app::models::BottleStatus::{Finished, Open, Sealed};
use app::models::ShelfState::{Owned, Tasted, Wishlist};
use app::models::{BottleStatus, FlavorTag, Product, ProductStatus, ShelfSort, ShelfState, Style, Tasting, User};
use app::stash::{NewBottles, bottles, shelf};
use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use laravel::time::civil::date;
use serde_json::{Value, json};

use common::friends::{befriend, share};
use common::{add_bottles, add_one, bourbon, put_on_shelf, send, shown_names, suggested_by};

const SORTS: [ShelfSort; 6] = [
    ShelfSort::RecentlyAdded,
    ShelfSort::Name,
    ShelfSort::MyRating,
    ShelfSort::Rarity,
    ShelfSort::Proof,
    ShelfSort::OpenFirst,
];

/// Someone who sorts by name, and their friend.
async fn two_friends() -> laravel::Result<(User, User)> {
    let me = create!(User::factory() { name: "Robin", shelf_sort: ShelfSort::Name }).await?;
    let friend = create!(User::factory() { name: "Wren Holloway", username: "wren_h" }).await?;
    befriend(&me, &friend).await?;
    Ok((me, friend))
}

async fn made(name: &str, style: Style, distillery: &str) -> laravel::Result<Product> {
    create!(Product::factory().approved() { name: name, styles: vec![style], distillery_name: distillery }).await
}

async fn bottle_that_is(person: &User, product: &Product, status: BottleStatus) -> laravel::Result<()> {
    let bottle = add_one(person, product).await?;
    match status {
        Sealed => {}
        Open => drop(bottles::open(person, bottle.id, date(2026, 4, 1)).await?),
        Finished => drop(bottles::finish(person, bottle.id, Sealed, date(2026, 4, 5)).await?),
    }
    Ok(())
}

async fn rated(person: &User, product: &Product, day: i8, stars: &str) -> laravel::Result<Tasting> {
    let (stars, tasted_on): (Decimal, _) = (stars.parse()?, date(2026, 3, day));
    let tasting = create!(Tasting::factory() {
        user: person, product: product, tasted_on: tasted_on, stars: stars
    })
    .await?;
    shelf::settle(person, product.id).await?;
    Ok(tasting)
}

fn page_of(friend: &User, asked: &str) -> String {
    format!("/friends/{}{asked}", friend.id)
}

async fn props(app: &Application, viewer: &User, path: &str) -> Value {
    let mut props = json!({});
    for name in ["profile", "tab", "filters", "sort", "choices", "totals", "bourbons"] {
        app.get(path)
            .acting_as(viewer)
            .await
            .assert_ok()
            .assert_inertia()
            .component("Friends/Show")
            .satisfies(name, |shown: Value| {
                props[name] = shown;
                true
            });
    }
    props
}

async fn names(app: &Application, viewer: &User, friend: &User, asked: &str) -> Vec<String> {
    shown_names(app, viewer, &page_of(friend, asked)).await
}

#[laravel::test]
async fn story_8_4_profile_says_what_they_have_and_like(app: Application) -> laravel::Result<()> {
    let (me, friend) = two_friends().await?;
    let known = bourbon("Amber").await?;
    add_one(&friend, &known).await?;
    add_one(&friend, &bourbon("Birch").await?).await?;
    put_on_shelf(&friend, &bourbon("Cedar").await?, Some(Tasted)).await?;
    let wanted = bourbon("Dune").await?;
    rated(&friend, &wanted, 1, "5").await?;
    shelf::put_on_wishlist(&friend, wanted.id, Some(Tasted)).await?;

    let tags = FlavorTag::query().order_by(FlavorTag::id).get().await?;
    let of = |picked: &[usize]| picked.iter().map(|at| tags[*at].id).collect::<Vec<_>>();
    // The seventh is on their best one, but only once. The eighth is on nothing good enough.
    for (day, stars, picked) in [
        (1, "4", &[5, 4, 3, 2, 1][..]),
        (2, "4.5", &[5, 4, 3, 2, 1]),
        (3, "5", &[5, 6]),
        (4, "3.5", &[7, 6]),
        (5, "3.5", &[7, 6]),
        (6, "3.5", &[7, 6]),
    ] {
        rated(&friend, &known, day, stars)
            .await?
            .flavor_tags()
            .sync(&of(picked))
            .await?;
    }
    // Mine say nothing about them.
    rated(&me, &known, 1, "5").await?.flavor_tags().sync(&of(&[8])).await?;

    let shown = props(&app, &me, &page_of(&friend, "")).await;
    let expected = [5, 1, 2, 3, 4].map(|at| tags[at].name.clone());
    assert_eq!(
        shown["profile"],
        json!({
            "friend": { "id": friend.id, "name": "Wren Holloway", "username": "wren_h" },
            "shares": { "stash": true, "wishlist": true },
            "counts": { "owned": 2, "tasted": 1 },
            "flavors": expected,
        })
    );
    assert_eq!(shown["totals"], json!({ "owned": 2, "tasted": 1, "wishlist": 1 }));
    Ok(())
}

#[laravel::test]
async fn story_8_4_has_the_tabs_filters_and_search_of_mine(app: Application) -> laravel::Result<()> {
    let (me, friend) = two_friends().await?;
    let owned = made("Amber Heron", Style::Wheated, "Made-Up Hollow").await?;
    bottle_that_is(&friend, &owned, Sealed).await?;
    rated(&friend, &owned, 1, "4").await?;
    let open = made("Birch Heron", Style::Bourbon, "Tin Shed").await?;
    bottle_that_is(&friend, &open, Open).await?;
    let tasted = made("Cedar Heron", Style::Bourbon, "Tin Shed").await?;
    put_on_shelf(&friend, &tasted, Some(Tasted)).await?;
    let wanted = made("Dune Heron", Style::Bourbon, "Far Mill").await?;
    put_on_shelf(&friend, &wanted, Some(Wishlist)).await?;
    // Neither on their shelf nor in the answers.
    add_one(&me, &made("Elm Heron", Style::Irish, "My Own").await?).await?;

    for (asked, expected) in [
        ("", &["Amber Heron", "Birch Heron"][..]),
        ("?tab=tasted", &["Cedar Heron"]),
        ("?tab=wishlist", &["Dune Heron"]),
        ("?status=open", &["Birch Heron"]),
        ("?style=wheated", &["Amber Heron"]),
        ("?distillery=Tin+Shed", &["Birch Heron"]),
        ("?rating=4", &["Amber Heron"]),
        ("?rating=none", &["Birch Heron"]),
        ("?q=heron", &["Amber Heron", "Birch Heron", "Cedar Heron", "Dune Heron"]),
        ("?q=heron&state=wishlist", &["Dune Heron"]),
        ("?q=heron&state=tasted", &["Cedar Heron"]),
    ] {
        assert_eq!(names(&app, &me, &friend, asked).await, expected, "{asked}");
    }
    let choices = props(&app, &me, &page_of(&friend, "")).await["choices"].take();
    assert_eq!(
        choices,
        json!({
            "statuses": ["open", "sealed"],
            "styles": ["bourbon", "wheated"],
            "distilleries": ["Far Mill", "Made-Up Hollow", "Tin Shed"],
            "best_rating": "4",
            "unrated": true,
        })
    );
    Ok(())
}

#[laravel::test]
async fn story_8_4_uses_my_sort(app: Application) -> laravel::Result<()> {
    let (me, mut friend) = two_friends().await?;
    update!(friend {
        shelf_sort: ShelfSort::Proof
    })
    .await?;
    for (name, proof, stars) in [("Amber", 90, "3"), ("Birch", 120, "2"), ("Cedar", 100, "5")] {
        let product = create!(Product::factory().approved() { name: name, proof: Decimal::from(proof) }).await?;
        add_one(&friend, &product).await?;
        rated(&friend, &product, 1, stars).await?;
        // My own ratings are the other way round.
        rated(&me, &product, 1, if name == "Birch" { "5" } else { "1" }).await?;
    }
    assert_eq!(names(&app, &me, &friend, "").await, ["Amber", "Birch", "Cedar"]);

    let page = page_of(&friend, "/sort?rating=2&common=true&status=finished&page=3");
    send(&app, &me, ("PUT", &page), "/friends", json!({ "sort": "my_rating" }))
        .await
        .assert_redirect_to(page_of(&friend, "?rating=2&common=true"));
    let me = User::find_or_fail(me.id).await?;
    assert_eq!(me.shelf_sort, ShelfSort::MyRating);
    assert_eq!(User::find_or_fail(friend.id).await?.shelf_sort, ShelfSort::Proof);
    assert_eq!(names(&app, &me, &friend, "").await, ["Cedar", "Amber", "Birch"]);

    send(&app, &me, ("PUT", &page), "/friends", json!({ "sort": "price" }))
        .await
        .assert_invalid(&["sort"]);
    Ok(())
}

#[laravel::test]
async fn sec_8_4_sorting_needs_a_friend(app: Application) -> laravel::Result<()> {
    let (me, stranger) = (User::factory().create().await?, User::factory().create().await?);
    for id in [stranger.id, 999_999_999] {
        let path = format!("/friends/{id}/sort");
        send(&app, &me, ("PUT", &path), "/friends", json!({ "sort": "proof" }))
            .await
            .assert_not_found();
    }
    assert_eq!(User::find_or_fail(me.id).await?.shelf_sort, ShelfSort::RecentlyAdded);
    Ok(())
}

#[laravel::test]
async fn story_8_4_killed_is_an_ordinary_word(app: Application) -> laravel::Result<()> {
    let (me, friend) = two_friends().await?;
    bottle_that_is(&friend, &bourbon("Zinc Heron").await?, Finished).await?;
    let half = bourbon("Tin Lark").await?;
    bottle_that_is(&friend, &half, Finished).await?;
    bottle_that_is(&friend, &half, Open).await?;
    put_on_shelf(&friend, &bourbon("Port Finished").await?, Some(Tasted)).await?;

    assert!(names(&app, &me, &friend, "?q=killed").await.is_empty());
    for typed in ["?q=finished", "?q=FINISHED", "?q=finished&status=finished"] {
        assert_eq!(names(&app, &me, &friend, typed).await, ["Port Finished"], "{typed}");
    }
    Ok(())
}

#[laravel::test]
async fn story_8_4_finished_shows_as_tasted(app: Application) -> laravel::Result<()> {
    let (me, friend) = two_friends().await?;
    let gone = bourbon("Amber").await?;
    bottle_that_is(&friend, &gone, Finished).await?;
    let half = bourbon("Birch").await?;
    for status in [Finished, Open, Sealed, Sealed] {
        bottle_that_is(&friend, &half, status).await?;
    }

    // Asking for finished ones is the same as asking for nothing.
    for asked in ["?tab=tasted", "?tab=tasted&status=finished"] {
        let shown = props(&app, &me, &page_of(&friend, asked)).await;
        assert_eq!(shown["filters"]["status"], json!(null), "{asked}");
        assert_eq!(shown["choices"]["statuses"], json!(["open", "sealed"]));
        assert_eq!(shown["bourbons"]["total"], 1);
        let row = &shown["bourbons"]["data"][0];
        assert_eq!((&row["name"], &row["state"]), (&json!("Amber"), &json!("tasted")));
        assert_eq!(row["finished"], 0);
    }
    let shown = props(&app, &me, &page_of(&friend, "?status=finished")).await;
    let row = &shown["bourbons"]["data"][0];
    assert_eq!(shown["bourbons"]["total"], 1);
    let counts = [&row["sealed"], &row["open"], &row["finished"]];
    assert_eq!(counts, [2, 1, 0]);
    for hidden in ["next_to_open", "next_to_finish", "my_photo_url"] {
        assert_eq!(row[hidden], json!(null), "{hidden}");
    }
    Ok(())
}

#[laravel::test]
async fn story_8_4_shows_their_stars_and_what_i_have_of_it(app: Application) -> laravel::Result<()> {
    let (me, friend) = two_friends().await?;
    for (name, mine) in [
        ("Amber", Some(Owned)),
        ("Birch", Some(Tasted)),
        ("Cedar", Some(Wishlist)),
        ("Dune", None),
    ] {
        let product = bourbon(name).await?;
        put_on_shelf(&me, &product, mine).await?;
        add_one(&friend, &product).await?;
        if name == "Amber" {
            rated(&friend, &product, 9, "4.5").await?;
            rated(&friend, &product, 2, "1").await?;
            rated(&me, &product, 1, "3").await?;
        }
    }
    let shown = props(&app, &me, &page_of(&friend, "")).await;
    let rows = shown["bourbons"]["data"].as_array().cloned().unwrap_or_default();
    let found: Vec<_> = rows
        .iter()
        .map(|row| (row["my_rating"].clone(), row["mine"].clone()))
        .collect();
    assert_eq!(
        found,
        [
            (json!("4.5"), json!({ "state": "owned", "rating": "3" })),
            (json!(null), json!({ "state": "tasted", "rating": null })),
            (json!(null), json!({ "state": "wishlist", "rating": null })),
            (json!(null), json!(null)),
        ]
    );
    Ok(())
}

#[laravel::test]
async fn story_8_4_in_common(app: Application) -> laravel::Result<()> {
    let (me, mut friend) = two_friends().await?;
    for (name, theirs, mine) in [
        ("Amber", Owned, Some(Owned)),
        ("Birch", Owned, Some(Tasted)),
        ("Cedar", Owned, Some(Wishlist)),
        ("Dune", Owned, None),
        ("Elm", Tasted, Some(Owned)),
        ("Fern", Tasted, None),
        ("Gorse", Wishlist, Some(Owned)),
    ] {
        let product = bourbon(name).await?;
        put_on_shelf(&friend, &product, Some(theirs)).await?;
        put_on_shelf(&me, &product, mine).await?;
    }
    // Rated once, and on the wishlist now: that counts for me, not for them.
    let mine = bourbon("Hazel").await?;
    add_one(&friend, &mine).await?;
    rated(&me, &mine, 1, "4").await?;
    shelf::put_on_wishlist(&me, mine.id, Some(Tasted)).await?;
    let theirs = bourbon("Ivy").await?;
    add_one(&me, &theirs).await?;
    rated(&friend, &theirs, 1, "4").await?;
    shelf::put_on_wishlist(&friend, theirs.id, Some(Tasted)).await?;
    // Someone else's rating is neither of us.
    let other = User::factory().create().await?;
    for name in ["Cedar", "Dune", "Fern"] {
        let product = Product::query().filter(Product::name.eq(name)).first_or_fail().await?;
        rated(&other, &product, 1, "4").await?;
    }

    for (asked, expected) in [
        ("?common=true", &["Amber", "Birch", "Hazel"][..]),
        ("?common=true&tab=tasted", &["Elm"]),
        ("?common=true&rating=none&status=sealed", &["Amber", "Birch", "Hazel"]),
        ("?common=true&q=distillery", &["Amber", "Birch", "Elm", "Hazel"]),
        ("?common=true&q=distillery&state=tasted", &["Elm"]),
        // Not on the wishlist.
        ("?common=true&tab=wishlist", &["Gorse", "Ivy"]),
        ("?common=true&q=distillery&state=wishlist", &["Gorse", "Ivy"]),
        ("?common=no", &["Amber", "Birch", "Cedar", "Dune", "Hazel"]),
    ] {
        assert_eq!(names(&app, &me, &friend, asked).await, expected, "{asked}");
        let shown = props(&app, &me, &page_of(&friend, asked)).await;
        let counts = !asked.contains("wishlist") && !asked.contains("no&") && asked.contains("true");
        assert_eq!(shown["filters"]["common"], counts, "{asked}");
        // The tabs keep their full numbers.
        assert_eq!(shown["totals"], json!({ "owned": 5, "tasted": 2, "wishlist": 2 }));
    }

    // An open tab doesn't narrow a search down, so there it does count.
    let found = names(&app, &me, &friend, "?common=true&tab=wishlist&q=distillery").await;
    assert_eq!(found, ["Amber", "Birch", "Elm", "Hazel"]);

    share(&mut friend, (false, true, false)).await?;
    for asked in ["?common=true", "?common=true&q=distillery"] {
        assert_eq!(names(&app, &me, &friend, asked).await, ["Gorse", "Ivy"], "{asked}");
    }
    Ok(())
}

/// A friend with something in every state, and one on the wishlist that has everything there is to hide.
async fn with_a_telling_wishlist(friend: &User) -> laravel::Result<()> {
    let owned = made("Amber Heron", Style::Wheated, "Made-Up Hollow").await?;
    bottle_that_is(friend, &owned, Open).await?;
    put_on_shelf(
        friend,
        &made("Birch Heron", Style::Irish, "Tin Shed").await?,
        Some(Tasted),
    )
    .await?;

    let plain = made("Cedar Heron", Style::Bourbon, "Far Mill").await?;
    put_on_shelf(friend, &plain, Some(Wishlist)).await?;
    let telling = made("Dune Heron", Style::Japanese, "Port Works").await?;
    bottle_that_is(friend, &telling, Finished).await?;
    let caramel = FlavorTag::query().order_by(FlavorTag::id).first_or_fail().await?;
    rated(friend, &telling, 1, "5")
        .await?
        .flavor_tags()
        .sync(&[caramel.id])
        .await?;
    shelf::put_on_wishlist(friend, telling.id, Some(Tasted)).await?;
    Ok(())
}

#[laravel::test]
async fn story_8_4_switched_off_tabs_are_gone(app: Application) -> laravel::Result<()> {
    let (me, mut friend) = two_friends().await?;
    with_a_telling_wishlist(&friend).await?;
    let (stash, wishes) = (&["Amber Heron"][..], &["Cedar Heron", "Dune Heron"][..]);

    for (switches, totals, counts, tabs) in [
        (
            (true, true),
            json!([1, 1, 2]),
            json!([1, 1]),
            [stash, &["Birch Heron"], wishes],
        ),
        (
            (true, false),
            json!([1, 1, null]),
            json!([1, 1]),
            [stash, &["Birch Heron"], stash],
        ),
        (
            (false, true),
            json!([null, null, 2]),
            json!([null, null]),
            [wishes, wishes, wishes],
        ),
        (
            (false, false),
            json!([null, null, null]),
            json!([null, null]),
            [&[], &[], &[]],
        ),
    ] {
        share(&mut friend, (switches.0, switches.1, false)).await?;
        for (tab, expected) in ["owned", "tasted", "wishlist"].into_iter().zip(tabs) {
            let shown = props(&app, &me, &page_of(&friend, &format!("?tab={tab}"))).await;
            let profile = &shown["profile"];
            assert_eq!(
                profile["shares"],
                json!({ "stash": switches.0, "wishlist": switches.1 })
            );
            assert_eq!(profile["counts"].is_null(), !switches.0);
            assert_eq!(json!([profile["counts"]["owned"], profile["counts"]["tasted"]]), counts);
            let all = &shown["totals"];
            assert_eq!(json!([all["owned"], all["tasted"], all["wishlist"]]), totals);
            assert_eq!(shown["bourbons"]["total"], expected.len(), "{switches:?} {tab}");
            assert_eq!(names(&app, &me, &friend, &format!("?tab={tab}")).await, expected);
        }
    }
    Ok(())
}

#[laravel::test]
async fn sec_8_4_a_private_wishlist_is_never_mentioned(app: Application) -> laravel::Result<()> {
    let (me, mut friend) = two_friends().await?;
    with_a_telling_wishlist(&friend).await?;
    share(&mut friend, (true, false, true)).await?;

    let shown = props(&app, &me, &page_of(&friend, "")).await;
    assert_eq!(shown["profile"]["flavors"], json!([]));
    assert_eq!(
        shown["choices"],
        json!({
            "statuses": ["open"],
            "styles": ["irish", "wheated"],
            "distilleries": ["Made-Up Hollow", "Tin Shed"],
            "best_rating": null,
            "unrated": true,
        })
    );
    // As if nobody had asked for the wishlist.
    for (asked, expected) in [
        ("?q=heron", &["Amber Heron", "Birch Heron"][..]),
        ("?q=heron&state=wishlist", &["Amber Heron", "Birch Heron"]),
        ("?q=heron&tab=wishlist", &["Amber Heron", "Birch Heron"]),
        ("?q=dune", &[]),
        ("?q=heron&rating=5", &[]),
        ("?tab=wishlist&style=japanese", &[]),
    ] {
        let shown = props(&app, &me, &page_of(&friend, asked)).await;
        assert_eq!(names(&app, &me, &friend, asked).await, expected, "{asked}");
        assert_eq!(shown["bourbons"]["total"], expected.len(), "{asked}");
        assert_eq!(
            (&shown["tab"], &shown["filters"]["state"]),
            (&json!("owned"), &json!(null))
        );
    }

    // With it shared, all of that is there.
    share(&mut friend, (true, true, false)).await?;
    let shown = props(&app, &me, &page_of(&friend, "?q=heron&state=wishlist&rating=5")).await;
    assert_eq!(shown["bourbons"]["data"][0]["my_rating"], "5");
    assert_eq!(shown["profile"]["flavors"].as_array().map(Vec::len), Some(1));
    assert_eq!(shown["choices"]["best_rating"], "5");
    // The finished bottle of it stays private.
    assert_eq!(shown["choices"]["statuses"], json!(["open"]));
    Ok(())
}

#[laravel::test]
async fn sec_8_4_a_private_stash_hints_at_no_rating_or_bottle(app: Application) -> laravel::Result<()> {
    let (mut me, mut friend) = two_friends().await?;
    with_a_telling_wishlist(&friend).await?;
    share(&mut friend, (false, true, true)).await?;

    for asked in [
        "",
        "?rating=5",
        "?rating=none",
        "?status=open",
        "?status=sealed",
        "?status=finished",
        "?q=heron",
        "?q=heron&state=owned",
        "?q=heron&state=tasted&rating=5",
    ] {
        let shown = props(&app, &me, &page_of(&friend, asked)).await;
        let filters = &shown["filters"];
        for name in ["rating", "status", "state"] {
            assert_eq!(filters[name], json!(null), "{asked} {name}");
        }
        assert_eq!(
            names(&app, &me, &friend, asked).await,
            ["Cedar Heron", "Dune Heron"],
            "{asked}"
        );
        for row in shown["bourbons"]["data"].as_array().into_iter().flatten() {
            assert_eq!(row["my_rating"], json!(null));
            assert_eq!([&row["sealed"], &row["open"], &row["finished"]], [0, 0, 0]);
        }
        assert_eq!(shown["profile"]["flavors"], json!([]));
        assert_eq!(
            shown["choices"],
            json!({
                "statuses": [],
                "styles": ["bourbon", "japanese"],
                "distilleries": ["Far Mill", "Port Works"],
                "best_rating": null,
                "unrated": false,
            })
        );
    }

    // By rating, the rated one would come first.
    for sort in [ShelfSort::MyRating, ShelfSort::OpenFirst] {
        update!(me { shelf_sort: sort }).await?;
        let shown = props(&app, &me, &page_of(&friend, "")).await;
        assert_eq!(shown["sort"], "name");
        assert_eq!(names(&app, &me, &friend, "").await, ["Cedar Heron", "Dune Heron"]);
    }
    for sort in [ShelfSort::Proof, ShelfSort::Rarity, ShelfSort::RecentlyAdded] {
        update!(me { shelf_sort: sort }).await?;
        let shown = props(&app, &me, &page_of(&friend, "")).await;
        assert_eq!(shown["sort"], json!(sort));
    }
    Ok(())
}

#[laravel::test]
async fn sec_8_4_recently_added_ignores_finished_bottles(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let (mut me, friend) = two_friends().await?;
    update!(me {
        shelf_sort: ShelfSort::RecentlyAdded
    })
    .await?;
    let (amber, birch) = (bourbon("Amber").await?, bourbon("Birch").await?);
    for product in [&amber, &birch] {
        add_one(&friend, product).await?;
        app.travel(1.minutes());
    }
    bottle_that_is(&friend, &amber, Finished).await?;
    assert_eq!(names(&app, &me, &friend, "").await, ["Birch", "Amber"]);
    // To themselves it was added last.
    assert_eq!(shown_names(&app, &friend, "/shelf").await, ["Amber", "Birch"]);

    app.travel(1.minutes());
    bottle_that_is(&friend, &amber, Sealed).await?;
    assert_eq!(names(&app, &me, &friend, "").await, ["Amber", "Birch"]);
    Ok(())
}

#[laravel::test]
async fn sec_8_4_unapproved_whiskeys_leave_no_trace(app: Application) -> laravel::Result<()> {
    let (mut me, friend) = two_friends().await?;
    add_one(&friend, &made("Amber Heron", Style::Bourbon, "Tin Shed").await?).await?;
    let caramel = FlavorTag::query().order_by(FlavorTag::id).first_or_fail().await?;
    let states: [Option<ShelfState>; 3] = [Some(Owned), Some(Tasted), Some(Wishlist)];
    for (number, state) in states.into_iter().enumerate() {
        for status in [ProductStatus::Draft, ProductStatus::Rejected] {
            let hidden = create!(Product::factory() {
                name: format!("Hidden Heron {number}"),
                status: status,
                styles: vec![Style::Japanese],
                distillery_name: "Secret Still",
            })
            .await?;
            suggested_by(&friend, &hidden).await?;
            put_on_shelf(&friend, &hidden, state).await?;
            if state == Some(Owned) {
                bottles::open(&friend, add_one(&friend, &hidden).await?.id, date(2026, 4, 1)).await?;
                rated(&friend, &hidden, 1, "5")
                    .await?
                    .flavor_tags()
                    .sync(&[caramel.id])
                    .await?;
            }
        }
    }

    for sort in SORTS {
        update!(me { shelf_sort: sort }).await?;
        for (asked, expected) in [
            ("", 1),
            ("?tab=tasted", 0),
            ("?tab=wishlist", 0),
            ("?q=heron", 1),
            ("?q=hidden", 0),
            ("?style=japanese", 0),
            ("?rating=5", 0),
            ("?status=open", 0),
            ("?page=2", 1),
        ] {
            let shown = props(&app, &me, &page_of(&friend, asked)).await;
            assert_eq!(shown["bourbons"]["total"], expected, "{asked}");
            assert_eq!(shown["bourbons"]["last_page"], 1);
            assert_eq!(shown["totals"], json!({ "owned": 1, "tasted": 0, "wishlist": 0 }));
            assert_eq!(shown["profile"]["counts"], json!({ "owned": 1, "tasted": 0 }));
            assert_eq!(shown["profile"]["flavors"], json!([]));
            assert_eq!(
                shown["choices"],
                json!({
                    "statuses": ["sealed"],
                    "styles": ["bourbon"],
                    "distilleries": ["Tin Shed"],
                    "best_rating": null,
                    "unrated": true,
                })
            );
        }
    }
    Ok(())
}

#[laravel::test]
async fn story_8_4_a_big_stash_takes_no_more_queries(app: Application) -> laravel::Result<()> {
    let queries = Arc::new(AtomicUsize::new(0));
    let counter = queries.clone();
    db::listen(move |_| {
        counter.fetch_add(1, Ordering::Relaxed);
    });

    let mut counts = Vec::new();
    for size in [2, 45] {
        let (me, friend) = (User::factory().create().await?, User::factory().create().await?);
        befriend(&me, &friend).await?;
        for number in 0..size {
            let product = bourbon(&format!("Zinc Heron {size} {number}")).await?;
            add_bottles(&friend, &product, &NewBottles::default()).await?;
            rated(&friend, &product, 1, "4").await?;
            add_one(&me, &product).await?;
        }
        for asked in ["", "?q=zinc", "?common=true&status=sealed&rating=4"] {
            queries.store(0, Ordering::Relaxed);
            app.get(page_of(&friend, asked))
                .acting_as(&me)
                .await
                .assert_inertia()
                .equals("bourbons.total", size);
            counts.push(queries.load(Ordering::Relaxed));
        }
    }
    assert!(counts[0] > 0);
    assert_eq!(counts[..3], counts[3..]);
    Ok(())
}

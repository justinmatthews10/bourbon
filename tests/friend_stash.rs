//! Stories 8.4 and 8.10: a friend's stash, and what it never tells. And 8.9: one's own page the way friends see it.

mod common;

use std::collections::HashMap;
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
    props_with(app, viewer, path, None).await
}

/// All the page gets of its own, and as `totals` the numbers that its tabs take from the profile. `in_details` is the
/// whiskey that the page before showed the details of.
async fn props_with(app: &Application, viewer: &User, path: &str, in_details: Option<&str>) -> Value {
    let mut request = app.get(path).acting_as(viewer);
    if let Some(id) = in_details {
        request = request.header("x-in-details", id);
    }
    let page = request.await.assert_ok().assert_inertia();
    page.component("Friends/Show");
    let mut props = json!({});
    for name in [
        "profile",
        "tab",
        "q",
        "filters",
        "sort",
        "choices",
        "chips",
        "bourbons",
        "in_details",
        "stoppers",
    ] {
        page.satisfies(name, |shown: Value| {
            props[name] = shown;
            true
        });
    }
    let profile = &props["profile"];
    props["totals"] = json!({
        "owned": profile["counts"]["owned"],
        "tasted": profile["counts"]["tasted"],
        "wishlist": profile["wished"],
    });
    props
}

async fn names(app: &Application, viewer: &User, friend: &User, asked: &str) -> Vec<String> {
    shown_names(app, viewer, &page_of(friend, asked)).await
}

#[laravel::test]
async fn story_8_4_profile_says_what_they_have(app: Application) -> laravel::Result<()> {
    let (me, friend) = two_friends().await?;
    let known = bourbon("Amber").await?;
    add_one(&friend, &known).await?;
    add_one(&friend, &bourbon("Birch").await?).await?;
    put_on_shelf(&friend, &bourbon("Cedar").await?, Some(Tasted)).await?;
    let wanted = bourbon("Dune").await?;
    rated(&friend, &wanted, 1, "5").await?;
    shelf::put_on_wishlist(&friend, wanted.id, Some(Tasted)).await?;

    let mut shown = props(&app, &me, &page_of(&friend, "")).await;
    // For blocking them. It's another one each time.
    assert!(shown["profile"]["shown"].take().is_string());
    assert_eq!(
        shown["profile"],
        json!({
            "friend": { "id": friend.id, "name": "Wren Holloway", "username": "wren_h" },
            "shares": { "stash": true, "wishlist": true },
            "counts": { "owned": 2, "tasted": 1 },
            "wished": 1,
            "shown": null,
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

    let page = page_of(&friend, "/sort?rating=2&compare=new&status=finished&page=3");
    send(&app, &me, ("PUT", &page), "/friends", json!({ "sort": "my_rating" }))
        .await
        .assert_redirect_to(page_of(&friend, "?rating=2&compare=new"));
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

    // There's no such tab, and nothing says there could be.
    let shown = props(&app, &me, &page_of(&friend, "?tab=finished")).await;
    assert_eq!(
        (&shown["tab"], &shown["bourbons"]["total"]),
        (&json!("owned"), &json!(1))
    );
    let shown = props(&app, &me, &page_of(&friend, "?q=amber&state=finished")).await;
    assert_eq!(
        (&shown["filters"]["state"], &shown["bourbons"]["total"]),
        (&json!(null), &json!(1))
    );
    assert_eq!(shown["profile"]["counts"], json!({ "owned": 1, "tasted": 1 }));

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
    for hidden in ["last_finished_on", "next_to_open", "next_to_finish", "my_photo_url"] {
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
            (json!("4.5"), json!({ "state": "owned", "rating": "3", "mark": "own" })),
            (json!(null), json!({ "state": "tasted", "rating": null, "mark": null })),
            (
                json!(null),
                json!({ "state": "wishlist", "rating": null, "mark": "want" })
            ),
            (json!(null), json!(null)),
        ]
    );
    Ok(())
}

/// How many each chip says, by its name in the address. One that isn't there is left out.
fn chips_of(shown: &Value) -> Vec<(&'static str, u64)> {
    let chips = ["want", "new", "both"].into_iter();
    chips
        .filter_map(|chip| Some((chip, shown["chips"][chip].as_u64()?)))
        .collect()
}

#[laravel::test]
async fn story_8_10_chips_count_what_they_leave(app: Application) -> laravel::Result<()> {
    let (me, friend) = two_friends().await?;
    // Every state of theirs together with every state of mine, in two styles, with and without a rating, sealed or open.
    let states = [Some(Owned), Some(Tasted), Some(Wishlist), None];
    let mut number: usize = 0;
    for theirs in states {
        for mine in states {
            for (style, distillery) in [(Style::Wheated, "Tin Shed"), (Style::Bourbon, "Far Mill")] {
                for has_rating in [true, false] {
                    number += 1;
                    let bird = if number.is_multiple_of(3) { "Heron" } else { "Lark" };
                    let product = made(&format!("{bird} {number:02}"), style, distillery).await?;
                    if theirs == Some(Owned) {
                        bottle_that_is(&friend, &product, if number.is_multiple_of(2) { Sealed } else { Open }).await?;
                    } else {
                        put_on_shelf(&friend, &product, theirs).await?;
                    }
                    if has_rating && theirs.is_some() {
                        let stars = if number.is_multiple_of(4) { "5" } else { "2.5" };
                        rated(&friend, &product, 1, stars).await?;
                        if theirs == Some(Wishlist) {
                            shelf::put_on_wishlist(&friend, product.id, Some(Tasted)).await?;
                        }
                    }
                    put_on_shelf(&me, &product, mine).await?;
                }
            }
        }
    }

    let mut counted = HashMap::new();
    for listed in [
        "",
        "tab=tasted",
        "q=heron",
        "q=lark&tab=wishlist",
        "q=heron&state=owned",
        "q=lark&state=tasted",
    ] {
        for narrowed in [
            "",
            "&style=wheated",
            "&rating=2",
            "&rating=none",
            "&status=open",
            "&status=sealed&distillery=Tin+Shed&style=wheated",
            "&style=irish",
        ] {
            let asked = format!("?{listed}{narrowed}");
            let shown = props(&app, &me, &page_of(&friend, &asked)).await;
            let chips = chips_of(&shown);
            assert!(!chips.is_empty(), "{asked}");
            assert_eq!(shown["filters"]["compare"], json!(null));
            let everything = names(&app, &me, &friend, &asked).await;
            let mut left = Vec::new();
            for (chip, count) in &chips {
                let pressed = format!("{asked}&compare={chip}");
                let after = props(&app, &me, &page_of(&friend, &pressed)).await;
                assert_eq!(after["bourbons"]["total"], *count, "{pressed}");
                assert_eq!(after["filters"]["compare"], *chip, "{pressed}");
                // The number of each is about what it would leave itself, whichever is on. The tabs keep theirs.
                assert_eq!(
                    (&after["chips"], &after["totals"]),
                    (&shown["chips"], &shown["totals"]),
                    "{pressed}"
                );
                let found = names(&app, &me, &friend, &pressed).await;
                assert_eq!(found.len() as u64, *count, "{pressed}");
                left.extend(found);
                *counted.entry(*chip).or_insert(0) += count;
            }
            // Never one that wasn't there without it, and none in two of them.
            assert!(left.iter().all(|name| everything.contains(name)), "{asked}");
            let all = left.len();
            left.sort();
            left.dedup();
            assert_eq!(left.len(), all, "{asked}");
        }
    }
    // Each of them did leave something.
    assert!(
        counted.len() == 3 && counted.values().all(|count| *count > 0),
        "{counted:?}"
    );
    Ok(())
}

#[laravel::test]
async fn story_8_10_chips_keep_what_they_say(app: Application) -> laravel::Result<()> {
    let (me, mut friend) = two_friends().await?;
    for (name, theirs, mine) in [
        ("Amber", Owned, Some(Owned)),
        ("Birch", Owned, Some(Tasted)),
        ("Cedar", Owned, Some(Wishlist)),
        ("Dune", Owned, None),
        ("Elm", Tasted, Some(Owned)),
        ("Fern", Tasted, None),
        ("Gorse", Wishlist, Some(Owned)),
        ("Heath", Wishlist, None),
    ] {
        let product = bourbon(name).await?;
        put_on_shelf(&friend, &product, Some(theirs)).await?;
        put_on_shelf(&me, &product, mine).await?;
    }
    // Rated once, and on my wishlist now: that's what I want.
    let mine = bourbon("Hazel").await?;
    add_one(&friend, &mine).await?;
    rated(&me, &mine, 1, "4").await?;
    shelf::put_on_wishlist(&me, mine.id, Some(Tasted)).await?;
    // Someone else's shelf is neither of us.
    let other = User::factory().create().await?;
    for name in ["Dune", "Fern"] {
        let product = Product::query().filter(Product::name.eq(name)).first_or_fail().await?;
        add_one(&other, &product).await?;
    }

    for (asked, expected) in [
        ("?compare=want", &["Cedar", "Hazel"][..]),
        ("?compare=new", &["Dune"]),
        ("?compare=both", &["Amber"]),
        ("?compare=new&tab=tasted", &["Fern"]),
        ("?compare=want&q=distillery", &["Cedar", "Hazel"]),
        ("?compare=new&q=distillery", &["Dune", "Fern"]),
        ("?compare=both&q=distillery", &["Amber"]),
        ("?compare=new&q=distillery&state=tasted", &["Fern"]),
        ("?compare=both&rating=none&status=sealed", &["Amber"]),
        // An open tab doesn't narrow a search down.
        ("?compare=new&tab=wishlist&q=distillery", &["Dune", "Fern"]),
    ] {
        assert_eq!(names(&app, &me, &friend, asked).await, expected, "{asked}");
    }
    // An old link, and one with a mistake in it, show everything.
    for asked in ["?common=true", "?compare=mine", "?compare="] {
        let shown = props(&app, &me, &page_of(&friend, asked)).await;
        assert_eq!(shown["filters"]["compare"], json!(null), "{asked}");
        assert!(shown["filters"].get("common").is_none());
        assert_eq!(
            names(&app, &me, &friend, asked).await,
            ["Amber", "Birch", "Cedar", "Dune", "Hazel"]
        );
    }

    share(&mut friend, (false, true, false)).await?;
    for asked in ["?compare=want", "?compare=new", "?compare=new&q=distillery"] {
        assert_eq!(names(&app, &me, &friend, asked).await, ["Gorse", "Heath"], "{asked}");
    }
    Ok(())
}

#[laravel::test]
async fn story_8_10_chips_that_cannot_apply_are_gone(app: Application) -> laravel::Result<()> {
    let (me, mut friend) = two_friends().await?;
    with_a_telling_wishlist(&friend).await?;
    let (all, only_new, none) = (&["want", "new", "both"][..], &["new"][..], &[][..]);
    for (switches, cases) in [
        (
            (true, true, false),
            &[
                ("?tab=owned", all),
                ("?tab=tasted", only_new),
                ("?tab=wishlist", none),
                ("?q=heron", all),
                ("?q=heron&tab=wishlist", all),
                ("?q=heron&state=owned", all),
                ("?q=heron&state=tasted", only_new),
                ("?q=heron&state=wishlist", none),
            ][..],
        ),
        // Without a wishlist to see, its tab shows what they own.
        (
            (true, false, false),
            &[("?tab=wishlist", all), ("?q=heron&state=wishlist", all)],
        ),
        (
            (false, true, false),
            &[
                ("?tab=owned", none),
                ("?tab=tasted", none),
                ("?q=heron", none),
                ("?q=heron&state=owned", none),
            ],
        ),
        ((false, false, false), &[("?tab=owned", none), ("?q=heron", none)]),
    ] {
        share(&mut friend, switches).await?;
        for (asked, expected) in cases {
            let shown = props(&app, &me, &page_of(&friend, asked)).await;
            let there: Vec<_> = chips_of(&shown).into_iter().map(|(chip, _)| chip).collect();
            assert_eq!(&there, expected, "{switches:?} {asked}");
            for chip in all {
                let shown = props(&app, &me, &page_of(&friend, &format!("{asked}&compare={chip}"))).await;
                let counts = expected.contains(chip);
                let expected = if counts { json!(chip) } else { json!(null) };
                assert_eq!(shown["filters"]["compare"], expected, "{asked} {chip}");
            }
        }
    }
    Ok(())
}

#[laravel::test]
async fn sec_8_10_notes_follow_the_switch(app: Application) -> laravel::Result<()> {
    let (me, mut friend) = two_friends().await?;
    let tags = FlavorTag::query().order_by(FlavorTag::id).get().await?;
    let owned = bourbon("Amber").await?;
    add_one(&friend, &owned).await?;
    let wished = bourbon("Birch").await?;
    // The latest by day was entered first. What an older one says isn't shown.
    for product in [&owned, &wished] {
        for (day, words, picked) in [(9, "Newest words", [3, 1]), (2, "Older words", [4, 5])] {
            let mut tasting = rated(&friend, product, day, "4.5").await?;
            update!(tasting { palate: words }).await?;
            let picked = picked.map(|at: usize| tags[at].id);
            tasting.flavor_tags().sync(&picked).await?;
        }
    }
    shelf::put_on_wishlist(&friend, wished.id, Some(Tasted)).await?;
    let plain = bourbon("Cedar").await?;
    add_one(&friend, &plain).await?;
    rated(&friend, &plain, 1, "3").await?;
    // Mine say nothing about theirs.
    let mut own = rated(&me, &plain, 2, "1").await?;
    update!(own { nose: "My own words" }).await?;
    own.flavor_tags().sync(&[tags[0].id]).await?;

    let note = json!({ "nose": null, "palate": "Newest words", "finish": null });
    let flavors = json!([tags[1].name, tags[3].name]);
    for switches in [
        (true, true, true),
        (true, true, false),
        (false, true, true),
        (true, false, true),
        (false, false, true),
    ] {
        share(&mut friend, switches).await?;
        let (stash, _, notes) = switches;
        for asked in ["?tab=owned", "?tab=wishlist", "?q=distillery"] {
            let path = page_of(&friend, asked);
            let shown = props(&app, &me, &path).await;
            for row in shown["bourbons"]["data"].as_array().into_iter().flatten() {
                let has_words = row["name"] != "Cedar";
                let expected = if stash && has_words { flavors.clone() } else { json!([]) };
                assert_eq!(row["flavors"], expected, "{switches:?} {asked}");
                let expected = if stash && notes && has_words {
                    note.clone()
                } else {
                    json!(null)
                };
                assert_eq!(row["note"], expected, "{switches:?} {asked}");
            }
            let page = app.get(&path).acting_as(&me).await.text();
            assert_eq!(page.contains("Newest words"), stash && notes, "{switches:?} {asked}");
            assert!(!page.contains("Older words") && !page.contains("My own words"));
        }
    }
    Ok(())
}

#[laravel::test]
async fn sec_8_10_details_stay_only_while_they_are_shared(app: Application) -> laravel::Result<()> {
    let (me, mut friend) = two_friends().await?;
    let (amber, birch) = (bourbon("Amber").await?, bourbon("Birch").await?);
    add_one(&friend, &amber).await?;
    put_on_shelf(&friend, &birch, Some(Wishlist)).await?;
    let hidden = create!(Product::factory() { name: "Hidden", status: ProductStatus::Draft }).await?;
    suggested_by(&friend, &hidden).await?;
    add_one(&friend, &hidden).await?;
    let not_theirs = bourbon("Cedar").await?;
    let left = async |asked: &str, id: &str| {
        let shown = props_with(&app, &me, &page_of(&friend, asked), Some(id)).await;
        shown["in_details"]["name"].clone()
    };

    let (first, second) = (amber.id.to_string(), birch.id.to_string());
    // Whatever leaves it out: another page, tab, filter or chip.
    for asked in ["?compare=both", "?style=irish", "?tab=tasted", "?page=2&tab=tasted"] {
        assert_eq!(left(asked, &first).await, "Amber", "{asked}");
    }
    assert_eq!(left("", &second).await, "Birch");
    // It's in the list already.
    assert_eq!(left("", &first).await, json!(null));
    for id in [hidden.id.to_string(), not_theirs.id.to_string()] {
        assert_eq!(left("?tab=tasted", &id).await, json!(null));
    }
    for id in ["", "0", "-1", "one", "99999999999999999999", "9223372036854775807"] {
        assert_eq!(left("?tab=tasted", id).await, json!(null), "{id}");
    }

    // With the chip on, it leaves the list the moment I want it, and says so.
    shelf::put_on_wishlist(&me, amber.id, None).await?;
    let shown = props_with(&app, &me, &page_of(&friend, "?compare=new"), Some(&first)).await;
    assert_eq!(shown["bourbons"]["total"], 0);
    assert_eq!(shown["in_details"]["mine"]["mark"], "want");

    share(&mut friend, (false, true, true)).await?;
    let shown = props_with(&app, &me, &page_of(&friend, ""), Some(&first)).await;
    assert_eq!(shown["in_details"], json!(null));
    share(&mut friend, (true, false, true)).await?;
    let shown = props_with(&app, &me, &page_of(&friend, ""), Some(&second)).await;
    assert_eq!(shown["in_details"], json!(null));
    Ok(())
}

/// Leaves out what a page says about whoever looks. That's all that the preview may lack.
fn without_the_viewer(mut shown: Value) -> Value {
    for name in ["chips", "in_details"] {
        shown[name].take();
    }
    shown["profile"]["shown"].take();
    for row in shown["bourbons"]["data"].as_array_mut().into_iter().flatten() {
        row["mine"].take();
    }
    // Addresses of its other pages.
    let links = shown["bourbons"].as_object_mut().into_iter().flatten();
    for (_, value) in links.filter(|(name, _)| !["data", "total", "current_page", "last_page"].contains(&name.as_str()))
    {
        value.take();
    }
    shown
}

#[laravel::test]
async fn sec_8_9_the_preview_shows_what_a_friend_sees(app: Application) -> laravel::Result<()> {
    let (me, mut friend) = two_friends().await?;
    with_a_telling_wishlist(&friend).await?;
    let secret = made("Amber Lark", Style::Bourbon, "Tin Shed").await?;
    let bought = NewBottles {
        count: 3,
        price: Some("4321.07".parse()?),
        store: Some("Quillfeather Spirits".to_owned()),
        purchase_date: Some(date(2019, 3, 4)),
        ..NewBottles::default()
    };
    let bottles = add_bottles(&friend, &secret, &bought).await?;
    bottles::open(&friend, bottles[0].id, date(2019, 4, 5)).await?;
    bottles::finish(&friend, bottles[0].id, Open, date(2019, 6, 7)).await?;
    update!(friend.bottles() { own_value: "8765.43".parse::<Decimal>()? }).await?;
    let mut tasting = rated(&friend, &secret, 7, "4").await?;
    update!(tasting {
        nose: "Persimmon and saddle soap"
    })
    .await?;
    let hidden = create!(Product::factory() { name: "Unapproved Moonquartz", status: ProductStatus::Draft }).await?;
    suggested_by(&friend, &hidden).await?;
    add_bottles(&friend, &hidden, &bought).await?;
    let mut email = friend.clone();
    update!(email {
        email: "secret-address@example.test",
        date_of_birth: date(1971, 2, 3)
    })
    .await?;

    for switches in [
        (true, true, true),
        (true, true, false),
        (true, false, true),
        (false, true, true),
        (false, false, true),
    ] {
        share(&mut friend, switches).await?;
        for asked in [
            "",
            "?tab=tasted",
            "?tab=wishlist",
            "?tab=tasted&status=finished",
            "?q=heron",
            "?q=finished",
            "?q=moonquartz",
            "?style=bourbon&rating=4",
            "?compare=both",
        ] {
            let page = app
                .get(format!("/friends/preview{asked}"))
                .acting_as(&friend)
                .await
                .assert_ok()
                .assert_inertia();
            page.component("Friends/Preview");
            let mut shown = json!({});
            for name in [
                "profile", "tab", "q", "filters", "sort", "choices", "bourbons", "stoppers",
            ] {
                page.satisfies(name, |value: Value| {
                    shown[name] = value;
                    true
                });
            }
            // Nothing about whoever looks: no menu, no marks, and no "You own it" on everything.
            assert_eq!(shown["profile"]["shown"], json!(null));
            assert_eq!(shown["filters"]["compare"], json!(null));
            for row in shown["bourbons"]["data"].as_array().into_iter().flatten() {
                assert_eq!(row["mine"], json!(null));
            }

            let text = shown.to_string();
            for secret in [
                "4321.07",
                "8765.43",
                "own_value",
                "Quillfeather Spirits",
                "secret-address@example.test",
                "Unapproved Moonquartz",
                "1971-02-03",
                "2019-03-04",
                "2019-04-05",
                "2019-06-07",
                "store_price",
                "\"finished\":1",
            ] {
                assert!(!text.contains(secret), "{switches:?} {asked} says {secret}");
            }
            let says_note = text.contains("Persimmon and saddle soap");
            assert!(!says_note || (switches.0 && switches.2), "{switches:?} {asked}");

            // And exactly what a friend gets, who asks for the same in the same order.
            let mut viewer = User::find_or_fail(me.id).await?;
            update!(viewer {
                shelf_sort: friend.shelf_sort
            })
            .await?;
            let friends_page = props(&app, &viewer, &page_of(&friend, &asked.replace("compare=both", ""))).await;
            let friends_page = without_the_viewer(friends_page);
            shown["chips"] = json!(null);
            shown["in_details"] = json!(null);
            shown["totals"] = friends_page["totals"].clone();
            assert_eq!(without_the_viewer(shown), friends_page, "{switches:?} {asked}");
        }
    }

    // It has something to say in the first place.
    share(&mut friend, (true, true, true)).await?;
    let page = app.get("/friends/preview").acting_as(&friend).await.assert_ok().text();
    assert!(page.contains("Amber Lark") && page.contains("Persimmon and saddle soap"));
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
async fn story_8_10_a_big_stash_takes_no_more_queries(app: Application) -> laravel::Result<()> {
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
        for asked in ["", "?q=zinc", "?compare=both&status=sealed&rating=4"] {
            queries.store(0, Ordering::Relaxed);
            app.get(page_of(&friend, asked))
                .acting_as(&me)
                .header("x-in-details", "999999999")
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

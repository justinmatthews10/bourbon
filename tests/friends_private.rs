//! Who sees what of whom. Every page that shows something of someone else is opened here by everyone who could try.

mod common;

use app::friends::{friend, friends};
use app::models::FriendshipState::{Accepted, Declined, Waiting};
use app::models::{Block, Bottle, BottleStatus, Friendship, Product, ProductStatus, Tasting, User};
use app::stash::{NewBottles, bottles, shelf};
use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use serde_json::json;

use common::friends::{befriend, between, block, share, with_username};
use common::{add_bottles, assert_not_found, bourbon};

/// What no page may ever say to anyone but the person it belongs to, whatever their switches say.
const SECRETS: [&str; 14] = [
    "4321.07",
    // Their own value for a bottle, and the parts of the page that would say it.
    "8765.43",
    "own_value",
    "at_store_prices",
    "Quillfeather Spirits",
    "secret-address@example.test",
    "Unapproved Moonquartz",
    "1971-02-03",
    "2019-03-04",
    "2019-04-05",
    "2019-06-07",
    // Everything about a bourbon of which only finished bottles are left would say so.
    "\"finished\":1",
    "\"finished\":2",
    "\"status\":\"finished\"",
];
/// What a whiskey costs in a store is for admins, and in the total of someone's own stats.
const STORE_PRICES: [&str; 2] = ["2468.13", "store_price"];
const NOTE: &str = "Persimmon and saddle soap";
const FRIEND: &str = "a friend";

/// Someone with something of everything that friends never see.
struct Watched {
    person: User,
    /// On their shelf with stars, a note, a price, a store and dates.
    known: Product,
}

async fn watched() -> laravel::Result<Watched> {
    let person = create!(User::factory() {
        name: "Wren Holloway",
        username: "wren_h",
        email: "secret-address@example.test",
        date_of_birth: date(1971, 2, 3),
    })
    .await?;
    let mut known = bourbon("Zinc Heron").await?;
    update!(known {
        store_price: "2468.13".parse::<Decimal>()?
    })
    .await?;
    let bought = NewBottles {
        count: 2,
        price: Some("4321.07".parse()?),
        store: Some("Quillfeather Spirits".to_owned()),
        purchase_date: Some(date(2019, 3, 4)),
        ..NewBottles::default()
    };
    let added = add_bottles(&person, &known, &bought).await?;
    bottles::open(&person, added[0].id, date(2019, 4, 5)).await?;
    bottles::finish(&person, added[0].id, BottleStatus::Open, date(2019, 6, 7)).await?;
    update!(person.bottles() { own_value: "8765.43".parse::<Decimal>()? }).await?;
    create!(Tasting {
        user: &person,
        product: &known,
        tasted_on: date(2026, 3, 7),
        stars: Decimal::from(4),
        nose: NOTE,
    })
    .await?;

    let gone = bourbon("Tin Weathervane").await?;
    let last = add_bottles(&person, &gone, &bought).await?;
    for bottle in last {
        bottles::finish(&person, bottle.id, BottleStatus::Sealed, date(2019, 6, 7)).await?;
    }

    let suggested = create!(Product::factory() { name: "Unapproved Moonquartz", status: ProductStatus::Draft }).await?;
    common::suggested_by(&person, &suggested).await?;
    add_bottles(&person, &suggested, &bought).await?;
    shelf::put_on_wishlist(&person, bourbon("Paper Lantern").await?.id, None).await?;
    Ok(Watched { person, known })
}

/// Every page that can show something of `Watched`.
fn pages(watched: &Watched) -> Vec<String> {
    let profile = format!("/friends/{}", watched.person.id);
    let mut pages: Vec<_> = [
        "/friends",
        "/friends/news",
        "/friends/news?page=2",
        "/friends/sharing",
        "/friends/preview",
        "/friends/find?q=wren",
        "/add/wren_h",
        "/shelf",
    ]
    .map(str::to_owned)
    .to_vec();
    pages.push(format!("/catalog/{}", watched.known.id));
    for asked in [
        "",
        "?tab=tasted",
        "?tab=finished",
        "?q=tin&state=finished",
        "?tab=wishlist",
        "?q=zinc",
        "?q=finished",
        "?q=killed",
        "?q=moonquartz",
        "?q=tin&status=finished",
        "?status=finished",
        "?common=true",
        "?compare=want",
        "?compare=new",
        "?compare=both",
        "?compare=new&tab=tasted",
        "?compare=new&q=zinc",
        "/stats",
        "/together",
    ] {
        pages.push(format!("{profile}{asked}"));
    }
    pages
}

/// The page as JSON would have it, because inside HTML its quotes are written in another way.
async fn text_of(app: &Application, viewer: &User, page: &str, status: u16) -> String {
    let response = app.get(page).acting_as(viewer).await;
    assert_eq!(response.status(), status, "{page}");
    response.text().replace("&quot;", "\"")
}

/// Fails if a page says one of the secrets, or the note while `note_shared` is false.
async fn keeps_secrets(app: &Application, viewer: &User, watched: &Watched, who: &str, note_shared: bool) {
    for page in pages(watched) {
        let is_theirs = page.starts_with(&format!("/friends/{}", watched.person.id));
        let status = if is_theirs && who != FRIEND { 404 } else { 200 };
        let text = text_of(app, viewer, &page, status).await;
        for secret in SECRETS.into_iter().chain(STORE_PRICES) {
            assert!(!text.contains(secret), "{page} tells {who} {secret}");
        }
        assert!(note_shared || !text.contains(NOTE), "{page} tells {who} the note");
    }
}

#[laravel::test]
async fn sec_friends_every_page_keeps_secrets(app: Application) -> laravel::Result<()> {
    let mut watched = watched().await?;
    let close = User::factory().create().await?;
    befriend(&close, &watched.person).await?;
    let stranger = User::factory().create().await?;
    let asked = User::factory().create().await?;
    between(&asked, &watched.person, Waiting).await?;
    let was_asked = User::factory().create().await?;
    between(&watched.person, &was_asked, Waiting).await?;
    let declined = User::factory().create().await?;
    between(&declined, &watched.person, Declined).await?;
    let former = User::factory().create().await?;
    befriend(&former, &watched.person).await?.delete().await?;
    let blocked = User::factory().create().await?;
    block(&watched.person, &blocked).await?;
    let blocker = User::factory().create().await?;
    block(&blocker, &watched.person).await?;
    let others = [
        (&stranger, "a stranger"),
        (&asked, "someone who asked"),
        (&was_asked, "someone who was asked"),
        (&declined, "someone who was declined"),
        (&former, "a former friend"),
        (&blocked, "someone blocked"),
        (&blocker, "someone who blocked them"),
    ];

    for switches in [
        (true, true, false),
        (true, true, true),
        (false, true, true),
        (true, false, false),
        (false, false, false),
    ] {
        share(&mut watched.person, switches).await?;
        let (stash, _, notes) = switches;
        keeps_secrets(&app, &close, &watched, FRIEND, stash && notes).await;
        for (viewer, who) in others {
            keeps_secrets(&app, viewer, &watched, who, false).await;
        }
    }

    // To all of them this person's page is the same as one of nobody.
    for (viewer, _) in others {
        for id in [watched.person.id, 999_999_999] {
            for part in ["", "/stats", "/together"] {
                app.get(format!("/friends/{id}{part}"))
                    .acting_as(viewer)
                    .await
                    .assert_not_found();
            }
        }
    }
    Ok(())
}

/// The test above can only find what it knows how to look for. The person's own pages do say all of it.
#[laravel::test]
async fn sec_friends_the_secrets_are_there_to_find(app: Application) -> laravel::Result<()> {
    let watched = watched().await?;
    let known = format!("/catalog/{}", watched.known.id);
    // One with a value of their own: the bottles of the other whiskeys got none.
    let of_known = watched.person.bottles().filter(Bottle::product_id.eq(watched.known.id));
    let bottle = of_known.order_by(Bottle::id).first_or_fail().await?;
    let edit = format!("/bottles/{}/edit", bottle.id);
    let mut own = String::new();
    for page in [
        "/shelf",
        "/shelf?tab=tasted",
        "/shelf?tab=finished",
        "/profile",
        "/analytics",
        &known,
        &edit,
    ] {
        own += &text_of(&app, &watched.person, page, 200).await;
    }
    // No page shows someone's date of birth, not even their own.
    for secret in SECRETS.into_iter().filter(|secret| *secret != "1971-02-03") {
        assert!(own.contains(secret), "{secret}");
    }
    assert!(own.contains(NOTE));
    Ok(())
}

#[laravel::test]
async fn sec_friends_only_after_both_agreed(_app: Application) -> laravel::Result<()> {
    let (me, other) = (with_username("robin").await?, with_username("Alex_1").await?);

    for (asker, asked) in [(&me, &other), (&other, &me)] {
        for state in [Waiting, Declined] {
            let row = between(asker, asked, state).await?;
            assert_not_found(friend(&me, other.id).await);
            assert_not_found(friend(&other, me.id).await);
            assert!(friends(&me).await?.is_empty() && friends(&other).await?.is_empty());
            row.delete().await?;
        }

        let row = between(asker, asked, Accepted).await?;
        let seen = friend(&me, other.id).await?;
        assert_eq!((seen.id(), seen.username()), (other.id, Some("Alex_1")));
        assert_eq!(friend(&other, me.id).await?.username(), Some("robin"));
        assert_not_found(friend(&me, me.id).await);
        row.delete().await?;
        assert_not_found(friend(&me, other.id).await);
    }
    Ok(())
}

#[laravel::test]
async fn sec_friends_a_block_ends_it_both_ways(_app: Application) -> laravel::Result<()> {
    let (me, other) = (User::factory().create().await?, User::factory().create().await?);
    let someone = User::factory().create().await?;
    befriend(&me, &other).await?;
    block(&me, &someone).await?;
    block(&someone, &other).await?;
    assert_eq!(friends(&me).await?.len(), 1);

    for (person, blocked) in [(&me, &other), (&other, &me)] {
        let row = block(person, blocked).await?;
        for (viewer, id) in [(&me, other.id), (&other, me.id)] {
            assert_not_found(friend(viewer, id).await);
            assert!(friends(viewer).await?.is_empty());
        }
        row.delete().await?;
    }
    Ok(())
}

#[laravel::test]
async fn sec_friends_pages_get_only_names(_app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    for name in ["zoe", "Bea", "adam"] {
        befriend(&create!(User::factory() { name: name }).await?, &me).await?;
    }
    let mine = friends(&me).await?;
    assert_eq!(
        mine.iter().map(|friend| friend.name()).collect::<Vec<_>>(),
        ["adam", "Bea", "zoe"]
    );

    let sent = serde_json::to_value(&mine[0])?;
    let fields: Vec<_> = sent
        .as_object()
        .into_iter()
        .flatten()
        .map(|(field, _)| field.as_str())
        .collect();
    assert_eq!(fields, ["id", "name", "username"]);
    Ok(())
}

#[laravel::test]
async fn sec_friends_switches_start_careful_and_count_at_once(_app: Application) -> laravel::Result<()> {
    let (me, mut other) = (User::factory().create().await?, User::factory().create().await?);
    befriend(&me, &other).await?;
    let id = other.id;
    let seen = async || {
        let friend = friend(&me, id).await?;
        let switches = (friend.shares_stash(), friend.shares_wishlist(), friend.shares_notes());
        Ok::<_, laravel::Error>(switches)
    };
    assert_eq!(seen().await?, (true, true, false));

    share(&mut other, (true, false, true)).await?;
    assert_eq!(seen().await?, (true, false, true));
    // Notes belong to ratings, which are part of the stash.
    share(&mut other, (false, true, true)).await?;
    assert_eq!(seen().await?, (false, true, false));
    Ok(())
}

#[laravel::test]
async fn sec_friends_changes_from_an_old_page_are_refused(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    for (method, path) in [
        ("PUT", "/friends/settings"),
        ("POST", "/friends/requests"),
        ("PUT", "/friends/requests/1"),
        ("DELETE", "/friends/requests/1"),
        ("POST", "/friends/blocks"),
        ("DELETE", "/friends/blocks/1"),
        ("PUT", "/friends/1/sort"),
        ("DELETE", "/friends/1"),
    ] {
        let request = || match method {
            "PUT" => app.put(path),
            "DELETE" => app.delete(path),
            _ => app.post(path),
        };
        request().await.assert_redirect_to("/login");
        // Someone else's page was still open.
        request().acting_as(&me).await.assert_redirect_to("/shelf");
    }
    Ok(())
}

#[laravel::test]
async fn story_8_3_friends_page_starts_empty(app: Application) -> laravel::Result<()> {
    app.get("/friends").await.assert_redirect_to("/login");
    let me = with_username("robin").await?;
    app.get("/friends")
        .acting_as(&me)
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_inertia()
        .component("Friends/Index")
        .equals("settings.username", "robin")
        .equals("friends_news", false)
        .satisfies("share_url", |url: String| {
            url.ends_with("/add/robin") && url.starts_with("http")
        })
        .equals("friends", json!([]))
        .equals("requests", json!([]));
    Ok(())
}

/// Whether the database itself refuses what `write` does.
async fn is_refused<T>(write: impl AsyncFnOnce() -> laravel::Result<T>) -> bool {
    let written = db::transaction(async |_| write().await).await;
    written.is_err_and(|error| db::is_check_violation(&error) || db::is_unique_violation(&error))
}

#[laravel::test]
async fn story_8_1_the_database_checks_usernames(_app: Application) -> laravel::Result<()> {
    with_username("SamR").await?;
    for wrong in [
        "samr",
        "ab",
        "a_name_with_21_letter",
        "sam r",
        "sam-r",
        "sam\n",
        "säm",
        "",
    ] {
        assert!(is_refused(async || with_username(wrong).await).await, "{wrong:?}");
    }
    for right in ["abc", "a_name_with_20_lette", "___", "007"] {
        assert!(!is_refused(async || with_username(right).await).await, "{right:?}");
    }
    // Any number of people without one.
    User::factory().create().await?;
    User::factory().create().await?;
    Ok(())
}

#[laravel::test]
async fn story_8_2_the_database_keeps_one_row_for_two_people(_app: Application) -> laravel::Result<()> {
    let (one, other) = (User::factory().create().await?, User::factory().create().await?);
    let third = User::factory().create().await?;
    let mut row = between(&other, &one, Waiting).await?;

    assert!(is_refused(async || befriend(&one, &other).await).await);
    let wrong_way = async || {
        create!(Friendship {
            low_user_id: third.id,
            high_user_id: one.id,
            asked_by: one.id
        })
        .await
    };
    assert!(is_refused(wrong_way).await);
    let asked_by_a_third = async || {
        create!(Friendship {
            low_user_id: one.id,
            high_user_id: third.id,
            asked_by: other.id
        })
        .await
    };
    assert!(is_refused(asked_by_a_third).await);
    assert!(is_refused(async || befriend(&one, &one).await).await);
    assert!(is_refused(async || block(&one, &one).await).await);
    block(&one, &other).await?;
    assert!(is_refused(async || block(&one, &other).await).await);
    assert!(is_refused(async || update!(row { taken_back: true }).await).await);
    assert_eq!(Block::query().count().await?, 1);

    // Found whichever of the two is named first, and only for exactly these two.
    befriend(&one, &third).await?;
    befriend(&third, &other).await?;
    for (first, second) in [(one.id, other.id), (other.id, one.id)] {
        let found = Friendship::query()
            .filter(Friendship::is_between(first, second))
            .get()
            .await?;
        assert_eq!(found.iter().map(|found| found.id).collect::<Vec<_>>(), [row.id]);
    }
    Ok(())
}

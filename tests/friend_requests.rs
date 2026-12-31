//! Finding someone by username, asking, and every answer (story 8.2).

mod common;

use app::friends::blocks::unblock;
use app::friends::{friend, friends};
use app::models::FriendshipState::{self, Accepted, Declined, Waiting};
use app::models::{Block, Friendship, User};
use laravel::auth::social::{self, Provider};
use laravel::http::client;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::testing::{MakesHttpRequests, TestResponse};
use laravel::time::ToSpan;
use serde_json::{Value, json};

use common::friends::{befriend, between, block, with_username};
use common::{assert_not_found, log_in, send, user_with_password};

const NOBODY: &str = "Nobody here has that username.";
const ALREADY_FRIENDS: &str = "You're friends already, so nothing was changed.";

async fn ask(app: &Application, person: &User, username: &str) -> TestResponse {
    let form = json!({ "username": username });
    send(app, person, ("POST", "/friends/requests"), "/friends/find?q=sam", form).await
}

async fn answer(app: &Application, person: &User, id: u64, answer: &str) -> TestResponse {
    let path = format!("/friends/requests/{id}");
    send(app, person, ("PUT", &path), "/friends", json!({ "answer": answer })).await
}

async fn take_back(app: &Application, person: &User, id: u64) -> TestResponse {
    let path = format!("/friends/requests/{id}");
    send(app, person, ("DELETE", &path), "/add/somebody", json!({})).await
}

/// One value of a page.
async fn shown(app: &Application, person: &User, page: &str, prop: &str) -> Value {
    let mut found = Value::Null;
    app.get(page)
        .acting_as(person)
        .await
        .assert_ok()
        .assert_inertia()
        .satisfies(prop, |value: Value| {
            found = value;
            true
        });
    found
}

async fn found(app: &Application, person: &User, q: &str) -> Vec<String> {
    let found = shown(app, person, &format!("/friends/find?q={q}"), "found").await;
    let names = found.as_array().into_iter().flatten();
    names
        .map(|one| one["username"].as_str().unwrap_or_default().to_owned())
        .collect()
}

/// How it stands with someone, on their share link and in search. Both say the same.
async fn standing(app: &Application, person: &User, username: &str) -> (Value, Option<u64>) {
    let person_shown = shown(app, person, &format!("/add/{username}"), "person").await;
    let searched = shown(app, person, &format!("/friends/find?q={username}"), "found").await;
    assert_eq!(searched[0], person_shown);
    (person_shown["standing"].clone(), person_shown["request"].as_u64())
}

async fn row(one: &User, other: &User) -> laravel::Result<Option<Friendship>> {
    let rows = Friendship::query().filter(Friendship::is_between(one.id, other.id));
    rows.first().await
}

/// What the table holds for two people: who asked, the answer, and whether it was taken back since.
async fn stored(one: &User, other: &User) -> laravel::Result<Option<(u64, FriendshipState, bool)>> {
    Ok(row(one, other)
        .await?
        .map(|row| (row.asked_by, row.state, row.taken_back)))
}

#[laravel::test]
async fn story_8_2_search_shows_only_usernames(app: Application) -> laravel::Result<()> {
    let me = with_username("sam_me").await?;
    create!(User::factory() { name: "Samuel Hidden", email: "samuel@example.test" }).await?;
    let sam = create!(User::factory() { name: "Quinn Secret", username: "SamR" }).await?;
    with_username("not_sam").await?;

    let one = shown(&app, &me, "/friends/find?q=%20sAm%20", "found").await;
    assert_eq!(
        one,
        json!([{ "username": "SamR", "standing": "none", "request": null }])
    );
    assert_eq!(shown(&app, &me, "/friends/find?q=%20sAm%20", "q").await, "sAm");
    for q in ["quinn", "samuel", "hidden", &sam.email] {
        assert!(found(&app, &me, q).await.is_empty(), "{q}");
    }
    app.get("/friends/find").await.assert_redirect_to("/login");
    Ok(())
}

#[laravel::test]
async fn story_8_2_search_starts_at_three_letters_and_stops_at_ten(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    for name in ["s_mantha", "sammy", "s_m"] {
        with_username(name).await?;
    }
    for q in ["", "s", "s_", "%20s_%20"] {
        assert!(found(&app, &me, q).await.is_empty(), "{q}");
    }
    // An underscore is only an underscore, and the exact one comes first.
    assert_eq!(found(&app, &me, "s_m").await, ["s_m", "s_mantha"]);
    for nonsense in ["%25%25%25", "sa%00m", "s%C3%A4m", "sam%25", "sam%5C", &"a".repeat(300)] {
        assert!(found(&app, &me, nonsense).await.is_empty(), "{nonsense}");
    }

    for number in 10..21 {
        with_username(&format!("Taster{number}")).await?;
    }
    let ten: Vec<_> = (10..20).map(|number| format!("Taster{number}")).collect();
    assert_eq!(found(&app, &me, "taster").await, ten);
    Ok(())
}

#[laravel::test]
async fn story_8_2_search_shows_how_it_stands(app: Application) -> laravel::Result<()> {
    let me = with_username("me_myself").await?;
    let names = [
        "pal_accepted",
        "pal_asked",
        "pal_blocked",
        "pal_blocker",
        "pal_declined",
        "pal_new",
    ];
    let mut pals = Vec::new();
    for name in names {
        pals.push(with_username(name).await?);
    }
    // Between others, so they say nothing about me.
    between(&pals[5], &pals[1], Waiting).await?;
    befriend(&pals[4], &pals[0]).await?;
    befriend(&pals[0], &me).await?;
    let asked = between(&me, &pals[1], Waiting).await?.id;
    block(&me, &pals[2]).await?;
    block(&pals[3], &me).await?;
    let declined = between(&me, &pals[4], Declined).await?.id;

    assert_eq!(
        shown(&app, &me, "/friends/find?q=pal", "found").await,
        json!([
            { "username": "pal_accepted", "standing": "friends", "request": null },
            { "username": "pal_asked", "standing": "requested", "request": asked },
            { "username": "pal_declined", "standing": "requested", "request": declined },
            { "username": "pal_new", "standing": "none", "request": null },
        ])
    );
    assert_eq!(
        standing(&app, &pals[1], "me_myself").await,
        (json!("asked_me"), Some(asked))
    );
    // Whoever declined can still ask.
    assert_eq!(standing(&app, &pals[4], "me_myself").await, (json!("none"), None));
    Ok(())
}

#[laravel::test]
async fn story_8_2_nothing_shared_until_accepted(app: Application) -> laravel::Result<()> {
    let me = create!(User::factory() { name: "Sam Porter", username: "samr" }).await?;
    let robin = create!(User::factory() { name: "Robin Ashdown", username: "Robin_A" }).await?;

    ask(&app, &me, " rObin_a ")
        .await
        .assert_redirect_contains("/friends/find?q=sam")
        .assert_session_has("status", "You asked Robin_A. You're friends once they accept.");
    let id = row(&me, &robin).await?.map(|row| row.id).unwrap_or_default();
    assert_eq!(standing(&app, &me, "robin_a").await, (json!("requested"), Some(id)));
    let request = shown(&app, &robin, "/friends", "requests").await[0].clone();
    assert_eq!(
        request,
        json!({ "id": id, "person_id": me.id, "name": "Sam Porter", "username": "samr", "shown": request["shown"] })
    );
    assert_eq!(shown(&app, &me, "/friends", "requests").await, json!([]));
    assert_not_found(friend(&me, robin.id).await);
    assert_not_found(friend(&robin, me.id).await);

    answer(&app, &robin, id, "accept")
        .await
        .assert_redirect_to("/friends")
        .assert_session_has("status", "You and Sam Porter are friends now.");
    assert_eq!(friend(&me, robin.id).await?.name(), "Robin Ashdown");
    assert_eq!(friend(&robin, me.id).await?.name(), "Sam Porter");
    assert_eq!(shown(&app, &robin, "/friends", "requests").await, json!([]));
    assert_eq!(standing(&app, &me, "robin_a").await, (json!("friends"), None));
    assert_eq!(standing(&app, &robin, "samr").await, (json!("friends"), None));
    Ok(())
}

#[laravel::test]
async fn story_8_2_requests_are_listed_newest_first(app: Application) -> laravel::Result<()> {
    let me = with_username("robin").await?;
    for name in ["first", "second", "third"] {
        between(&with_username(name).await?, &me, Waiting).await?;
    }
    between(&with_username("no_longer").await?, &me, Declined).await?;
    befriend(&with_username("friend").await?, &me).await?;
    between(&me, &with_username("asked_by_me").await?, Waiting).await?;
    between(&with_username("one").await?, &with_username("two").await?, Waiting).await?;

    let requests = shown(&app, &me, "/friends", "requests").await;
    let names: Vec<_> = requests
        .as_array()
        .into_iter()
        .flatten()
        .map(|one| &one["username"])
        .collect();
    assert_eq!(names, ["third", "second", "first"]);
    Ok(())
}

#[laravel::test]
async fn story_8_2_both_asked_makes_friends(app: Application) -> laravel::Result<()> {
    let (me, robin) = (with_username("samr").await?, with_username("robin").await?);
    ask(&app, &me, "robin").await;
    ask(&app, &robin, "samr")
        .await
        .assert_session_has("status", format!("You and {} are friends now.", me.name));

    assert_eq!(stored(&me, &robin).await?, Some((me.id, Accepted, false)));
    assert_eq!(friends(&me).await?.len(), 1);
    assert_eq!(friends(&robin).await?.len(), 1);
    Ok(())
}

/// What the person who asked can see: every answer they get, and what the pages say after it. The request's number is
/// only told apart from the one before.
async fn seen_by_the_asker(app: &Application, me: &User, robin: &User, declines: bool) -> laravel::Result<Vec<String>> {
    let mut seen = Vec::new();
    let mut ids = Vec::new();
    for turn in ["ask", "answered", "ask", "take back", "ask", "take back"] {
        let id = ids.last().copied().unwrap_or_default();
        let response = match turn {
            "ask" => Some(ask(app, me, "robin").await),
            "take back" => Some(take_back(app, me, id).await),
            _ => {
                if declines {
                    answer(app, robin, id, "decline").await.assert_redirect_to("/friends");
                }
                None
            }
        };
        if let Some(response) = response {
            let location = response.header("location").map(ToString::to_string);
            let mut status = Value::Null;
            response.assert_session_where("status", |text: Value| {
                status = text;
                true
            });
            seen.push(format!("{turn}: {} {location:?} {status}", response.status()));
        }
        let (how, request) = standing(app, me, "robin").await;
        seen.push(format!(
            "{turn}: {how}, new number: {}",
            request.is_some_and(|id| !ids.contains(&id))
        ));
        ids.extend(request);
        // An old page, about a request that was taken back.
        if turn == "take back" {
            seen.push(format!("again: {}", take_back(app, me, id).await.status()));
        }
        seen.push(shown(app, me, "/friends", "requests").await.to_string());
        // The list of whom I asked, with the number as above.
        let sent = shown(app, me, "/friends/find", "sent").await;
        let listed: Vec<_> = sent.as_array().into_iter().flatten().collect();
        assert_eq!(listed.first().and_then(|one| one["id"].as_u64()), request, "{turn}");
        let names: Vec<_> = listed.iter().map(|one| &one["username"]).collect();
        seen.push(format!("{turn}: asked {names:?}"));
    }
    Ok(seen)
}

#[laravel::test]
async fn story_8_2_declined_stays_quiet(app: Application) -> laravel::Result<()> {
    let (me, robin) = (with_username("samr").await?, with_username("robin").await?);
    let unanswered = seen_by_the_asker(&app, &me, &robin, false).await?;
    assert_eq!(stored(&me, &robin).await?, None);
    let declined = seen_by_the_asker(&app, &me, &robin, true).await?;
    assert_eq!(stored(&me, &robin).await?, Some((me.id, Declined, true)));
    assert_eq!(declined, unanswered);
    assert!(unanswered.contains(&"ask: \"requested\", new number: true".to_owned()));

    // Asked again, and the one who declined isn't shown it.
    ask(&app, &me, "robin").await;
    assert_eq!(shown(&app, &robin, "/friends", "requests").await, json!([]));
    assert_eq!(shown(&app, &robin, "/friends", "friends_news").await, false);

    // They can still ask. Then both asked, so they're friends at once, as when nobody had said no.
    let friends_now = format!("You and {} are friends now.", me.name);
    ask(&app, &robin, "samr")
        .await
        .assert_session_has("status", friends_now);
    assert_eq!(stored(&me, &robin).await?, Some((me.id, Accepted, false)));
    Ok(())
}

#[laravel::test]
async fn story_8_2_day_limit(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let me = with_username("samr").await?;
    let declined = with_username("declined").await?;
    let mut taken_back = between(&me, &declined, Declined).await?;
    update!(taken_back { taken_back: true }).await?;
    for number in 0..22 {
        with_username(&format!("person_{number}")).await?;
    }
    for number in 0..19 {
        ask(&app, &me, &format!("person_{number}")).await;
    }
    // None of these is a new request.
    ask(&app, &me, "person_0").await;
    ask(&app, &me, "nobody_here").await.assert_session_has("status", NOBODY);
    let asked_me = with_username("asked_me").await?;
    between(&asked_me, &me, Waiting).await?;
    ask(&app, &me, "person_19").await;
    assert_eq!(standing(&app, &me, "person_19").await.0, "requested");

    let too_many = "You asked 20 people today, the most there is. You can ask again in 24 hours.";
    for name in ["person_20", "declined"] {
        ask(&app, &me, name).await.assert_session_has("status", too_many);
        assert_eq!(standing(&app, &me, name).await, (json!("none"), None), "{name}");
    }
    // Saying yes always works, and other people have their own 20.
    ask(&app, &me, "asked_me").await;
    assert_eq!(stored(&me, &asked_me).await?, Some((asked_me.id, Accepted, false)));
    ask(&app, &asked_me, "person_20").await;
    assert_eq!(standing(&app, &asked_me, "person_20").await.0, "requested");

    // Not one by one during the day.
    for (later, wait) in [(1_350.minutes(), "90 minutes"), (30.minutes(), "60 minutes")] {
        app.travel(later);
        let too_many = format!("You asked 20 people today, the most there is. You can ask again in {wait}.");
        ask(&app, &me, "person_20").await.assert_session_has("status", too_many);
    }
    app.travel(61.minutes());
    ask(&app, &me, "person_20").await;
    assert_eq!(standing(&app, &me, "person_20").await.0, "requested");
    Ok(())
}

#[laravel::test]
async fn story_8_2_asking_takes_a_username_of_your_own(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let robin = with_username("robin").await?;
    let nameless = User::factory().create().await?;
    ask(&app, &me, "robin")
        .await
        .assert_session_has("status", "Pick a username first, so they can see who asks.");
    assert_eq!(Friendship::query().count().await?, 0);
    assert_eq!(
        shown(&app, &me, "/add/robin", "settings").await["username"],
        Value::Null
    );

    // Someone without one can't be asked, and saying yes takes none.
    for name in ["", " ", "null", &nameless.name] {
        ask(&app, &robin, name).await;
    }
    assert_eq!(Friendship::query().count().await?, 0);
    let id = between(&robin, &me, Waiting).await?.id;
    answer(&app, &me, id, "accept").await;
    assert_eq!(friends(&me).await?.len(), 1);
    Ok(())
}

/// A link to nobody, to someone blocked and to someone who blocked me all say the same, and so does asking them.
#[laravel::test]
async fn story_8_2_a_link_says_the_same_for_nobody_and_for_blocked(app: Application) -> laravel::Result<()> {
    let me = with_username("samr").await?;
    let (blocked, blocker) = (with_username("blocked").await?, with_username("blocker").await?);
    block(&me, &blocked).await?;
    block(&blocker, &me).await?;
    // A block between two others doesn't count.
    let robin = with_username("robin").await?;
    block(&robin, &blocked).await?;
    assert_eq!(standing(&app, &me, "ROBIN").await, (json!("none"), None));
    assert_eq!(shown(&app, &me, "/add/ROBIN", "person").await["username"], "robin");

    for name in [
        "nobody_here",
        "blocked",
        "blocker",
        "samr",
        "rob",
        "robi_",
        "ro%00bin",
        "s%C3%A4m",
        "robin%20x",
    ] {
        assert_eq!(
            shown(&app, &me, &format!("/add/{name}"), "person").await,
            Value::Null,
            "{name}"
        );
    }
    for name in [
        "nobody_here",
        "blocked",
        "blocker",
        "samr",
        "rob",
        "robi_",
        "ro\0bin",
        "säm",
    ] {
        ask(&app, &me, name)
            .await
            .assert_redirect_contains("/friends/find?q=sam")
            .assert_session_has("status", NOBODY);
    }
    assert_eq!(Friendship::query().count().await?, 0);
    Ok(())
}

/// Everything anyone can do to the row of two people, from every state it can be in.
#[laravel::test]
async fn sec_friends_only_the_asked_person_accepts(app: Application) -> laravel::Result<()> {
    let asker = with_username("asker").await?;
    let asked = with_username("asked").await?;
    let third = with_username("third").await?;
    let by_asker = |state, taken_back| Some((asker.id, state, taken_back));
    let by_asked = |state| Some((asked.id, state, false));

    let waiting = by_asker(Waiting, false);
    let accepted = by_asker(Accepted, false);
    let declined = by_asker(Declined, false);
    let taken_back = by_asker(Declined, true);
    // The state, then what's left after the one who asked did it, and after the one who was asked did. `Err` is a 404.
    let table = [
        ("ask", None, Ok(waiting), Ok(by_asked(Waiting))),
        ("ask", waiting, Ok(waiting), Ok(accepted)),
        ("ask", accepted, Ok(accepted), Ok(accepted)),
        // They both asked by then.
        ("ask", declined, Ok(declined), Ok(accepted)),
        ("ask", taken_back, Ok(declined), Ok(by_asked(Waiting))),
        ("accept", None, Err(()), Err(())),
        ("accept", waiting, Err(()), Ok(accepted)),
        ("accept", accepted, Err(()), Ok(accepted)),
        ("accept", declined, Err(()), Err(())),
        ("accept", taken_back, Err(()), Err(())),
        ("decline", None, Err(()), Err(())),
        ("decline", waiting, Err(()), Ok(declined)),
        ("decline", accepted, Err(()), Ok(accepted)),
        ("decline", declined, Err(()), Err(())),
        ("decline", taken_back, Err(()), Err(())),
        ("take back", None, Err(()), Err(())),
        ("take back", waiting, Ok(None), Err(())),
        ("take back", accepted, Ok(accepted), Err(())),
        ("take back", declined, Ok(taken_back), Err(())),
        ("take back", taken_back, Err(()), Err(())),
    ];
    for (action, before, after_asker, after_asked) in table {
        for (who, after) in [(&asker, after_asker), (&asked, after_asked), (&third, Err(()))] {
            let id = match before {
                Some((_, state, taken)) => {
                    let mut row = between(&asker, &asked, state).await?;
                    if taken {
                        update!(row { taken_back: true }).await?;
                    }
                    row.id
                }
                None => 999_999_999,
            };
            let other = if who.id == asked.id { "asker" } else { "asked" };
            let response = match action {
                "ask" => ask(&app, who, other).await,
                "take back" => take_back(&app, who, id).await,
                _ => answer(&app, who, id, action).await,
            };

            let cell = format!("{action}, {before:?}, by {:?}", who.username);
            // Someone else can ask one of the two, which is about another row.
            let refused = after.is_err() && action != "ask";
            assert_eq!(response.status() == 404, refused, "{cell}");
            assert!(refused || response.status().is_redirection(), "{cell}");
            assert_eq!(stored(&asker, &asked).await?, after.unwrap_or(before), "{cell}");
            let unchanged = action != "ask" && before == accepted && after == Ok(accepted);
            if unchanged {
                response.assert_session_has("status", ALREADY_FRIENDS);
            }
            Friendship::query().delete().await?;
        }
    }
    Ok(())
}

#[laravel::test]
async fn sec_friends_nonsense_answers_change_nothing(app: Application) -> laravel::Result<()> {
    let (me, robin) = (with_username("samr").await?, with_username("robin").await?);
    let id = between(&robin, &me, Waiting).await?.id;
    answer(&app, &me, id, "maybe").await.assert_redirect();
    let path = format!("/friends/requests/{id}");
    send(&app, &me, ("PUT", &path), "/friends", json!({}))
        .await
        .assert_redirect();
    send(&app, &me, ("POST", "/friends/requests"), "/friends", json!({}))
        .await
        .assert_redirect();
    for id in ["0", "-1", "99999999999999999999", "abc"] {
        let path = format!("/friends/requests/{id}");
        for (method, form) in [("PUT", json!({ "answer": "accept" })), ("DELETE", json!({}))] {
            send(&app, &me, (method, &path), "/friends", form)
                .await
                .assert_not_found();
        }
    }
    assert_eq!(stored(&me, &robin).await?, Some((robin.id, Waiting, false)));
    Ok(())
}

/// The login page is the same for every link, so a guest learns nothing about who exists.
#[laravel::test]
async fn story_8_2_a_guest_lands_on_the_link(app: Application) -> laravel::Result<()> {
    let _http = client::fake();
    with_username("robin").await?;
    user_with_password("sam@example.test").await?;
    let guest = app.get("/add/robin").await;
    guest.assert_redirect_to("/login");
    app.get("/add/nobody_here").await.assert_redirect_to("/login");

    let form = [("email", "sam@example.test"), ("password", common::PASSWORD)];
    let logged_in = app.post("/login").with_cookies_from(&guest).form(form).await;
    logged_in.assert_redirect_contains("/add/robin");

    let form = [
        ("name", "Alex Reed"),
        ("email", "alex@example.test"),
        ("date_of_birth", "1985-06-15"),
        ("password", common::PASSWORD),
    ];
    let guest = app.get("/add/robin").await;
    let signed_up = app.post("/register").with_cookies_from(&guest).form(form).await;
    signed_up.assert_redirect_contains("/add/robin");
    // Used once: after that, logging in opens the stash as always.
    log_in(&app, "alex@example.test", common::PASSWORD)
        .await
        .assert_redirect_to("/shelf");
    Ok(())
}

#[laravel::test]
async fn story_8_2_a_guest_with_google_lands_on_the_link(app: Application) -> laravel::Result<()> {
    with_username("robin").await?;
    let sam = social::User::fake("google-123")
        .name("Sam Porter")
        .verified_email("sam@gmail.com");
    let _google = social::fake().with(Provider::GOOGLE, sam);
    let guest = app.get("/add/robin").await;
    let callback = app.get("/auth/google/callback").with_cookies_from(&guest).await;
    callback.assert_redirect_to("/register/google");
    app.post("/register/google")
        .with_cookies_from(&callback)
        .form([("date_of_birth", "1985-06-15"), ("shown_email", "sam@gmail.com")])
        .await
        .assert_redirect_contains("/add/robin");
    Ok(())
}

#[laravel::test]
async fn sec_friends_trying_usernames_has_a_limit_per_person(app: Application) -> laravel::Result<()> {
    let me = with_username("me_myself").await?;
    let other = with_username("Other").await?;
    app.freeze_time();
    let look = async |person, page: &str| app.get(page).acting_as(person).await;

    // Search and share links count together.
    for _ in 0..30 {
        look(&me, "/friends/find?q=oth").await.assert_ok();
        look(&me, "/add/other").await.assert_ok();
    }
    look(&me, "/friends/find?q=oth").await.assert_status(429);
    look(&me, "/add/other").await.assert_status(429);

    // Nobody has this one, so the limit of new requests a day doesn't count these.
    for _ in 0..30 {
        ask(&app, &me, "nobody_at_all").await.assert_redirect();
    }
    ask(&app, &me, "nobody_at_all").await.assert_status(429);

    // A refused username says that it's taken.
    let settings = json!({ "username": "Other", "shares_stash": true, "shares_wishlist": true, "shares_notes": false });
    let pick = async |person| send(&app, person, ("PUT", "/friends/settings"), "/profile", settings.clone()).await;
    for _ in 0..30 {
        assert_ne!(pick(&me).await.status(), 429);
    }
    pick(&me).await.assert_status(429);

    look(&other, "/friends/find?q=me_").await.assert_ok();
    ask(&app, &other, "nobody_at_all").await.assert_redirect();
    assert_ne!(pick(&other).await.status(), 429);
    Ok(())
}

#[laravel::test]
async fn story_8_2_an_at_sign_before_a_username_is_ignored(app: Application) -> laravel::Result<()> {
    let me = with_username("me_myself").await?;
    with_username("Sam_Sips").await?;

    let found = shown(&app, &me, "/friends/find?q=%20@sam", "found").await;
    assert_eq!(found[0]["username"], "Sam_Sips");
    assert_eq!(shown(&app, &me, "/friends/find?q=%20@sam", "q").await, "sam");
    Ok(())
}

/// AC 8.2: "If we both asked, we're friends at once", and "declining isn't announced".
#[laravel::test]
async fn story_8_2_regression_asking_back_does_not_tell_about_a_no(app: Application) -> laravel::Result<()> {
    let (me, robin) = (with_username("samr").await?, with_username("robin").await?);
    let mut outcomes = Vec::new();
    for declines in [false, true] {
        Friendship::query().delete().await?;
        ask(&app, &me, "robin").await;
        if declines {
            let id = Friendship::query().first_or_fail().await?.id;
            let path = format!("/friends/requests/{id}");
            send(&app, &robin, ("PUT", &path), "/friends", json!({ "answer": "decline" })).await;
        }
        // I still see Requested. Now they ask me too.
        ask(&app, &robin, "samr").await;
        app.get("/add/robin")
            .acting_as(&me)
            .await
            .assert_inertia()
            .satisfies("person", |person: Value| {
                outcomes.push(person["standing"].clone());
                true
            });
    }
    assert_eq!(outcomes[1], outcomes[0], "after a no | never answered");
    Ok(())
}

/// Also when most of them come late: a day that starts over would let 39 through in a few minutes.
#[laravel::test]
async fn story_8_2_day_limit_holds_for_any_24_hours(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let me = with_username("samr").await?;
    for number in 0..22 {
        with_username(&format!("person_{number}")).await?;
    }
    ask(&app, &me, "person_0").await;
    app.travel(23.hours());
    for number in 1..20 {
        ask(&app, &me, &format!("person_{number}")).await;
    }
    app.travel(61.minutes());
    // The first one is over a day ago, so there's room for one.
    ask(&app, &me, "person_20").await;
    assert_eq!(standing(&app, &me, "person_20").await.0, "requested");
    let too_many = "You asked 20 people today, the most there is. You can ask again in 23 hours.";
    ask(&app, &me, "person_21").await.assert_session_has("status", too_many);
    assert_eq!(standing(&app, &me, "person_21").await.0, "none");
    Ok(())
}

/// Whom this person asked, as "Waiting for an answer" lists them: the request's number and the username.
async fn sent(app: &Application, person: &User) -> Vec<(u64, Value)> {
    let sent = shown(app, person, "/friends/find", "sent").await;
    let sent = sent.as_array().into_iter().flatten();
    sent.map(|one| (one["id"].as_u64().unwrap_or_default(), one["username"].clone()))
        .collect()
}

#[laravel::test]
async fn story_8_8_lists_whom_i_asked(app: Application) -> laravel::Result<()> {
    let me = with_username("samr").await?;
    assert!(sent(&app, &me).await.is_empty());
    let first = with_username("first").await?;
    let mut nameless = with_username("second").await?;
    let mut expected = Vec::new();
    for person in [&first, &nameless, &with_username("third").await?] {
        ask(&app, &me, person.username.as_deref().unwrap_or_default()).await;
        let id = row(&me, person).await?.map(|row| row.id).unwrap_or_default();
        expected.insert(0, (id, json!(person.username)));
    }
    assert_eq!(sent(&app, &me).await, expected);

    // None of these waits for an answer to me.
    befriend(&me, &with_username("friend").await?).await?;
    between(&with_username("asked_me").await?, &me, Waiting).await?;
    between(&with_username("declined_by_me").await?, &me, Declined).await?;
    between(&first, &nameless, Waiting).await?;
    let mut old = between(&me, &with_username("taken_back").await?, Declined).await?;
    update!(old { taken_back: true }).await?;
    // This one is from before the username was kept.
    between(&me, &with_username("long_ago").await?, Waiting).await?;
    // Still there after they removed their username.
    update!(nameless {
        username: None::<String>
    })
    .await?;
    assert_eq!(sent(&app, &me).await, expected);
    assert!(sent(&app, &first).await.is_empty());

    take_back(&app, &me, expected[0].0)
        .await
        .assert_session_has("status", "Your request is taken back. You can ask again.");
    assert_eq!(sent(&app, &me).await, expected[1..]);
    Ok(())
}

/// All the data of a page, without the moment it was made.
async fn everything_on(app: &Application, person: &User, page: &str) -> laravel::Result<Value> {
    let response = app.get(page).acting_as(person).await;
    let mut props = serde_json::to_value(&response.assert_ok().assert_inertia().page().props)?;
    let made_at = props.as_object_mut().and_then(|props| props.remove("made_at"));
    assert!(made_at.is_some(), "{page}");
    Ok(props)
}

/// The pages of whoever asked are the same to the letter before and after the answer, also a day later.
#[laravel::test]
async fn sec_8_8_declined_looks_like_waiting(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let me = with_username("samr").await?;
    let mut people = Vec::new();
    for name in ["pal_one", "pal_two", "pal_three"] {
        let person = with_username(name).await?;
        ask(&app, &me, name).await;
        people.push(person);
        app.travel(1.hour());
    }
    let pages = ["/friends/find", "/friends/find?q=pal", "/add/pal_two", "/friends"];
    let seen = async || {
        let mut seen = Vec::new();
        for page in pages {
            seen.push(everything_on(&app, &me, page).await?);
        }
        Ok::<_, laravel::Error>(seen)
    };
    let waiting = seen().await?;
    assert_eq!(waiting[0]["sent"].as_array().map(Vec::len), Some(3));

    // The one in the middle first, so that an order by time of answer would show.
    for (person, name) in [(&people[1], "pal_two"), (&people[0], "pal_one")] {
        app.travel(1.hour());
        let id = row(&me, person).await?.map(|row| row.id).unwrap_or_default();
        answer(&app, person, id, "decline").await;
        assert_eq!(stored(&me, person).await?, Some((me.id, Declined, false)));
        assert_eq!(seen().await?, waiting, "{name} said no");
    }

    // One field more would be enough to tell.
    let fields: Vec<_> = waiting[0]["sent"][0]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(key, _)| key.as_str())
        .collect();
    assert_eq!(fields, ["id", "username"]);
    Ok(())
}

async fn rename(person: &User, username: &str) -> laravel::Result<()> {
    let mut person = person.clone();
    update!(person { username: username }).await
}

/// Or else someone who said no could never get away from whoever asked.
#[laravel::test]
async fn sec_8_8_a_new_username_stays_unknown_to_whoever_asked(app: Application) -> laravel::Result<()> {
    let me = with_username("samr").await?;
    let (declined, waiting) = (with_username("pal_one").await?, with_username("pal_two").await?);
    for name in ["pal_one", "pal_two"] {
        ask(&app, &me, name).await;
    }
    let before = everything_on(&app, &me, "/friends/find").await?;
    let id = row(&me, &declined).await?.map(|row| row.id).unwrap_or_default();
    answer(&app, &declined, id, "decline").await;

    for (person, new) in [(&declined, "new_one"), (&waiting, "new_two")] {
        rename(person, new).await?;
        assert_eq!(everything_on(&app, &me, "/friends/find").await?, before, "{new}");
    }
    // Asking under the new name shows that they know it, whatever the answer was.
    for new in ["new_one", "new_two"] {
        ask(&app, &me, new).await;
    }
    let names: Vec<_> = sent(&app, &me).await.into_iter().map(|(_, name)| name).collect();
    assert_eq!(names, [json!("new_two"), json!("new_one")]);
    Ok(())
}

#[laravel::test]
async fn sec_8_8_a_block_looks_like_waiting(app: Application) -> laravel::Result<()> {
    let me = with_username("samr").await?;
    let blocker = with_username("pal_one").await?;
    let waiting = with_username("pal_two").await?;
    for name in ["pal_one", "pal_two"] {
        ask(&app, &me, name).await;
    }
    let before = everything_on(&app, &me, "/friends/find").await?;
    let id = row(&me, &blocker).await?.map(|row| row.id).unwrap_or_default();

    let form = json!({ "person": me.id });
    send(&app, &blocker, ("POST", "/friends/blocks"), "/friends", form)
        .await
        .assert_redirect_to("/friends");
    assert_eq!(everything_on(&app, &me, "/friends/find").await?, before);
    let never_seen = async || {
        assert_eq!(shown(&app, &blocker, "/friends", "requests").await, json!([]));
        assert_eq!(shown(&app, &blocker, "/friends", "friends_news").await, json!(false));
        answer(&app, &blocker, id, "accept").await.assert_not_found();
    };
    never_seen().await;

    let blocked = Block::query().first_or_fail().await?.id;
    unblock(&blocker, blocked).await?;
    never_seen().await;
    assert_eq!(everything_on(&app, &me, "/friends/find").await?, before);
    assert_eq!(standing(&app, &me, "pal_one").await, (json!("requested"), Some(id)));
    assert_eq!(standing(&app, &blocker, "samr").await.0, "none");

    // The same answers for both, now and the second time.
    let other = row(&me, &waiting).await?.map(|row| row.id).unwrap_or_default();
    for id in [id, other] {
        take_back(&app, &me, id)
            .await
            .assert_session_has("status", "Your request is taken back. You can ask again.");
        take_back(&app, &me, id).await.assert_not_found();
    }
    assert!(sent(&app, &me).await.is_empty());
    // Asked again: still as quiet.
    ask(&app, &me, "pal_one").await;
    assert_eq!(sent(&app, &me).await.len(), 1);
    never_seen().await;
    Ok(())
}

/// Requests from before the username was kept.
#[laravel::test]
async fn story_8_8_old_requests_are_taken_back_from_search(app: Application) -> laravel::Result<()> {
    let me = with_username("samr").await?;
    for (name, state) in [("pal_one", Waiting), ("pal_two", Declined)] {
        let old = between(&me, &with_username(name).await?, state).await?;
        assert!(sent(&app, &me).await.is_empty(), "{name}");
        assert_eq!(standing(&app, &me, name).await, (json!("requested"), Some(old.id)));
        ask(&app, &me, name).await;
        assert_eq!(sent(&app, &me).await, [(old.id, json!(name))]);
        take_back(&app, &me, old.id)
            .await
            .assert_session_has("status", "Your request is taken back. You can ask again.");
        assert!(sent(&app, &me).await.is_empty(), "{name}");
    }
    Ok(())
}

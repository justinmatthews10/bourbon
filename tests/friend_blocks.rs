//! Removing and blocking (story 8.3), and the list of who is blocked (story 8.9).

mod common;

use app::friends::{friend, friends};
use app::models::FriendshipState::{self, Accepted, Declined, Waiting};
use app::models::{Block, Friendship, User};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::testing::{MakesHttpRequests, TestResponse};
use serde_json::{Value, json};

use common::friends::{befriend, between, block, with_username};
use common::{PASSWORD, assert_not_found, send};

async fn remove(app: &Application, person: &User, other: u64) -> TestResponse {
    let path = format!("/friends/{other}");
    send(app, person, ("DELETE", &path), "/friends?page=2", json!({})).await
}

async fn send_block(app: &Application, person: &User, other: u64) -> TestResponse {
    let form = json!({ "person": other });
    send(app, person, ("POST", "/friends/blocks"), "/friends", form).await
}

async fn unblock(app: &Application, person: &User, id: u64) -> TestResponse {
    let path = format!("/friends/blocks/{id}");
    send(app, person, ("DELETE", &path), "/friends/sharing", json!({})).await
}

async fn ask(app: &Application, person: &User, username: &str) -> TestResponse {
    let form = json!({ "username": username });
    send(app, person, ("POST", "/friends/requests"), "/friends", form).await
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

/// The proof that comes with the menu on a page about a friend, for blocking them.
async fn proof(app: &Application, person: &User, friend: u64) -> Value {
    let proof = shown(app, person, &format!("/friends/{friend}/together"), "profile.shown").await;
    assert!(proof.is_string());
    proof
}

/// Presses Block on a page that was opened earlier, with the proof it got there.
async fn send_shown_block(app: &Application, person: &User, other: u64, sealed: &Value) -> TestResponse {
    let form = json!({ "person": other, "shown": sealed });
    send(app, person, ("POST", "/friends/blocks"), "/friends", form).await
}

/// Who blocked whom.
async fn blocks() -> laravel::Result<Vec<(u64, u64)>> {
    let blocks = Block::query().order_by(Block::id).get().await?;
    Ok(blocks
        .into_iter()
        .map(|block| (block.user_id, block.blocked_id))
        .collect())
}

#[laravel::test]
async fn story_8_3_friends_are_listed_with_their_names(app: Application) -> laravel::Result<()> {
    let me = with_username("samr").await?;
    let robin = create!(User::factory() { name: "Robin Ashdown", username: "robin" }).await?;
    let alex = create!(User::factory() { name: "alex reed" }).await?;
    befriend(&robin, &me).await?;
    befriend(&me, &alex).await?;
    between(&with_username("waiting").await?, &me, Waiting).await?;
    let listed = shown(&app, &me, "/friends", "friends").await;
    let listed: Vec<_> = listed
        .as_array()
        .into_iter()
        .flatten()
        .map(|one| json!([one["id"], one["name"], one["username"]]))
        .collect();
    assert_eq!(
        listed,
        [
            json!([alex.id, "alex reed", null]),
            json!([robin.id, "Robin Ashdown", "robin"]),
        ]
    );
    Ok(())
}

#[laravel::test]
async fn story_8_3_removing_ends_both_sides(app: Application) -> laravel::Result<()> {
    let me = with_username("samr").await?;
    let robin = create!(User::factory() { name: "Robin Ashdown", username: "robin" }).await?;
    let other = with_username("other").await?;
    befriend(&me, &robin).await?;
    befriend(&me, &other).await?;
    befriend(&robin, &other).await?;

    remove(&app, &me, robin.id)
        .await
        .assert_redirect_to("/friends")
        .assert_session_has("status", "Robin Ashdown is off your friends list.");
    assert_not_found(friend(&me, robin.id).await);
    assert_not_found(friend(&robin, me.id).await);
    assert_eq!(friends(&me).await?.len(), 1);
    assert_eq!(friends(&robin).await?.len(), 1);

    // They aren't told, and either of the two can ask again, as if nothing had happened.
    assert_eq!(shown(&app, &robin, "/friends", "friends_news").await, false);
    for (person, username) in [(&me, "robin"), (&robin, "samr")] {
        assert_eq!(
            shown(&app, person, &format!("/add/{username}"), "person").await,
            json!({ "username": username, "standing": "none", "request": null })
        );
    }
    ask(&app, &robin, "samr").await;
    assert_eq!(shown(&app, &me, "/friends", "requests").await[0]["username"], "robin");
    Ok(())
}

#[laravel::test]
async fn story_8_3_blocked_cannot_find_or_ask(app: Application) -> laravel::Result<()> {
    let me = with_username("samr").await?;
    let robin = create!(User::factory() { name: "Robin Ashdown", username: "robin" }).await?;
    befriend(&robin, &me).await?;

    send_block(&app, &me, robin.id)
        .await
        .assert_redirect_to("/friends")
        .assert_session_has(
            "status",
            "Robin Ashdown is blocked. They can't find you or ask you, and they aren't told.",
        );
    assert_eq!(blocks().await?, [(me.id, robin.id)]);
    assert_eq!(Friendship::query().count().await?, 0);
    for (person, username) in [(&robin, "samr"), (&me, "robin")] {
        assert!(friends(person).await?.is_empty());
        assert_eq!(
            shown(&app, person, &format!("/add/{username}"), "person").await,
            Value::Null
        );
        assert_eq!(
            shown(&app, person, &format!("/friends/find?q={username}"), "found").await,
            json!([])
        );
        ask(&app, person, username)
            .await
            .assert_session_has("status", "Nobody here has that username.");
    }
    assert_eq!(Friendship::query().count().await?, 0);

    // On my list only.
    let id = Block::query().first_or_fail().await?.id;
    assert_eq!(
        shown(&app, &me, "/friends/sharing", "blocked").await,
        json!([{ "id": id, "username": "robin" }])
    );
    assert_eq!(shown(&app, &robin, "/friends/sharing", "blocked").await, json!([]));

    unblock(&app, &me, id)
        .await
        .assert_redirect_to("/friends/sharing")
        .assert_session_has("status", "Unblocked. That doesn't make you friends again.");
    assert!(blocks().await?.is_empty() && friends(&me).await?.is_empty());
    assert_eq!(shown(&app, &robin, "/add/samr", "person").await["standing"], "none");
    Ok(())
}

#[laravel::test]
async fn story_8_3_blocked_people_are_listed_newest_first(app: Application) -> laravel::Result<()> {
    let me = with_username("samr").await?;
    block(&me, &with_username("first").await?).await?;
    block(&me, &User::factory().create().await?).await?;
    let last = with_username("last").await?;
    block(&me, &last).await?;
    block(&last, &me).await?;
    let blocked = shown(&app, &me, "/friends/sharing", "blocked").await;
    let names: Vec<_> = blocked
        .as_array()
        .into_iter()
        .flatten()
        .map(|one| &one["username"])
        .collect();
    assert_eq!(names, [&json!("last"), &Value::Null, &json!("first")]);
    Ok(())
}

/// Everyone who could try, from every state two people can be in.
#[laravel::test]
async fn sec_friends_only_the_two_can_end_it(app: Application) -> laravel::Result<()> {
    let asker = with_username("asker").await?;
    let asked = with_username("asked").await?;
    let third = with_username("third").await?;
    // Whether the one who asked can do it, and the one who was asked. A person who asked can't block to find out more:
    // it's refused while nobody answered, and just the same after a no.
    let table: [(Option<(FriendshipState, bool)>, _, _); 5] = [
        (None, (false, false), (false, false)),
        (Some((Waiting, false)), (false, false), (false, true)),
        (Some((Accepted, false)), (true, true), (true, true)),
        // After a no they're only known by what the page showed (`shown`).
        (Some((Declined, false)), (false, false), (false, false)),
        (Some((Declined, true)), (false, false), (false, false)),
    ];
    for (state, removing, blocking) in table {
        for (action, (by_asker, by_asked)) in [("remove", removing), ("block", blocking)] {
            for (who, allowed) in [(&asker, by_asker), (&asked, by_asked), (&third, false)] {
                if let Some((state, taken_back)) = state {
                    let mut row = between(&asker, &asked, state).await?;
                    if taken_back {
                        update!(row { taken_back: true }).await?;
                    }
                }
                let other = if who.id == asked.id { asker.id } else { asked.id };
                let response = match action {
                    "remove" => remove(&app, who, other).await,
                    _ => send_block(&app, who, other).await,
                };

                let cell = format!("{action}, {state:?}, by {:?}", who.username);
                assert_eq!(response.status() == 404, !allowed, "{cell}");
                let rows = Friendship::query().get().await?;
                let left: Vec<_> = rows.iter().map(|row| (row.state, row.taken_back)).collect();
                // After a block, a request stays as declined: whoever asked could see it go.
                let kept = match state {
                    Some((state, taken_back)) if allowed && action == "block" && state != Accepted => {
                        Some((Declined, taken_back))
                    }
                    _ => state.filter(|_| !allowed),
                };
                assert_eq!(left, Vec::from_iter(kept), "{cell}");
                let expected = Vec::from_iter((allowed && action == "block").then_some((who.id, other)));
                assert_eq!(blocks().await?, expected, "{cell}");
                Friendship::query().delete().await?;
                Block::query().delete().await?;
            }
        }
    }
    Ok(())
}

#[laravel::test]
async fn sec_friends_block_and_unblock_only_your_own(app: Application) -> laravel::Result<()> {
    let (me, robin) = (with_username("samr").await?, with_username("robin").await?);
    let id = block(&me, &robin).await?.id;
    for person in [&robin, &with_username("third").await?] {
        unblock(&app, person, id).await.assert_not_found();
    }
    // Already blocked, by me or by them: the same as for someone who was never a friend.
    send_block(&app, &me, robin.id).await.assert_not_found();
    send_block(&app, &robin, me.id).await.assert_not_found();
    for nobody in [me.id, 999_999_999, 0] {
        send_block(&app, &me, nobody).await.assert_not_found();
        remove(&app, &me, nobody).await.assert_not_found();
        unblock(&app, &me, nobody + 1_000_000_000).await.assert_not_found();
    }
    for nonsense in [
        json!({}),
        json!({ "person": "robin" }),
        json!({ "person": -1 }),
        json!({ "person": u64::MAX }),
    ] {
        let response = send(&app, &me, ("POST", "/friends/blocks"), "/friends", nonsense.clone()).await;
        assert!(!response.status().is_server_error(), "{nonsense}");
    }
    assert_eq!(blocks().await?, [(me.id, robin.id)]);
    Ok(())
}

#[laravel::test]
async fn story_8_3_deleted_account_leaves_nothing(app: Application) -> laravel::Result<()> {
    let me = create!(User::factory() { username: "samr", password: PASSWORD }).await?;
    let mut others = Vec::new();
    for name in ["one", "two", "three", "four", "five", "six"] {
        others.push(with_username(name).await?);
    }
    befriend(&me, &others[0]).await?;
    befriend(&others[1], &me).await?;
    between(&me, &others[2], Waiting).await?;
    between(&others[3], &me, Declined).await?;
    block(&me, &others[4]).await?;
    block(&others[5], &me).await?;
    let kept = befriend(&others[0], &others[1]).await?.id;
    block(&others[2], &others[3]).await?;

    app.post("/profile/delete")
        .acting_as(&me)
        .form([("shown_email", me.email.as_str()), ("password", PASSWORD)])
        .await
        .assert_redirect_to("/login");

    assert!(User::find(me.id).await?.is_none());
    assert_eq!(Friendship::query().pluck(Friendship::id).await?, [kept]);
    assert_eq!(blocks().await?, [(others[2].id, others[3].id)]);
    assert_eq!(
        shown(&app, &others[0], "/friends/find?q=samr", "found").await,
        json!([])
    );
    assert_eq!(shown(&app, &others[5], "/friends/sharing", "blocked").await, json!([]));
    // Free for someone else.
    with_username("samr").await?;
    Ok(())
}

#[laravel::test]
async fn story_8_3_dot_for_a_request(app: Application) -> laravel::Result<()> {
    let (me, robin) = (with_username("samr").await?, with_username("robin").await?);
    let dot = async |person: &User| shown(&app, person, "/recommendations", "friends_news").await;
    assert_eq!(dot(&me).await, false);

    let mut row = between(&robin, &me, Waiting).await?;
    assert_eq!((dot(&me).await, dot(&robin).await), (json!(true), json!(false)));
    // Looking isn't answering.
    assert_eq!(shown(&app, &me, "/friends", "friends_news").await, true);
    assert_eq!(dot(&me).await, true);
    for state in [Accepted, Declined] {
        update!(row { state: state }).await?;
        assert_eq!((dot(&me).await, dot(&robin).await), (json!(false), json!(false)));
    }
    Ok(())
}

#[laravel::test]
async fn sec_friends_a_new_username_stays_unknown_to_whoever_blocked_them(app: Application) -> laravel::Result<()> {
    let me = with_username("me_myself").await?;
    let mut other = with_username("Old_Name").await?;
    befriend(&me, &other).await?;
    send(
        &app,
        &me,
        ("POST", "/friends/blocks"),
        "/friends",
        json!({ "person": other.id }),
    )
    .await
    .assert_redirect();
    update!(other { username: "New_Name" }).await?;

    let page = app.get("/friends/sharing").acting_as(&me).await;
    page.assert_ok();
    page.assert_inertia().equals("blocked.0.username", "Old_Name");
    Ok(())
}

#[laravel::test]
async fn story_8_3_a_block_counts_after_the_other_one_ended_it(app: Application) -> laravel::Result<()> {
    let me = with_username("samr").await?;
    let mut robin = create!(User::factory() { name: "Robin Ashdown", username: "robin" }).await?;
    for (asker, prop) in [(&me, "friends"), (&robin, "requests")] {
        let state = if prop == "friends" { Accepted } else { Waiting };
        let row = between(asker, if prop == "friends" { &robin } else { &me }, state).await?;
        let sealed = match prop {
            "friends" => proof(&app, &me, robin.id).await,
            _ => shown(&app, &me, "/friends", prop).await[0]["shown"].clone(),
        };
        row.delete().await?;

        // Twice, as from two old tabs.
        for _ in 0..2 {
            send_shown_block(&app, &me, robin.id, &sealed)
                .await
                .assert_redirect_to("/friends")
                .assert_session_has(
                    "status",
                    "Robin Ashdown is blocked. They can't find you or ask you, and they aren't told.",
                );
        }
        assert_eq!(blocks().await?, [(me.id, robin.id)], "{prop}");
        Block::query().delete().await?;
    }

    // Under the names I knew, not the ones they took since. And whatever became of my new request, it's over.
    befriend(&me, &robin).await?.delete().await?;
    let row = befriend(&me, &robin).await?;
    let sealed = proof(&app, &me, robin.id).await;
    row.delete().await?;
    update!(robin {
        name: "Someone New",
        username: "hidden_now"
    })
    .await?;
    for state in [Waiting, Declined] {
        between(&me, &robin, state).await?;
        send_shown_block(&app, &me, robin.id, &sealed)
            .await
            .assert_session_where("status", |status: String| {
                status.starts_with("Robin Ashdown is blocked.")
            });
        assert_eq!(Friendship::query().count().await?, 0);
        assert_eq!(
            shown(&app, &me, "/friends/sharing", "blocked").await[0]["username"],
            "robin"
        );
        Block::query().delete().await?;
    }
    Ok(())
}

/// Or else anyone could go through all ids and read the names in the answers.
#[laravel::test]
async fn sec_friends_a_block_needs_someone_who_was_shown(app: Application) -> laravel::Result<()> {
    let me = with_username("samr").await?;
    let (robin, third) = (with_username("robin").await?, with_username("third").await?);
    let mine = befriend(&me, &robin).await?;
    let theirs = befriend(&third, &robin).await?;
    let sealed_for_me = proof(&app, &me, robin.id).await;
    let sealed_for_third = proof(&app, &third, robin.id).await;
    mine.delete().await?;
    theirs.delete().await?;
    let changed = sealed_for_me
        .as_str()
        .map(|sealed| format!("{}A", &sealed[..sealed.len() - 1]));

    for (person, sealed, why) in [
        (robin.id, Value::Null, "nothing"),
        (robin.id, json!("made up"), "made up"),
        (robin.id, json!(changed), "changed"),
        (robin.id, sealed_for_third, "someone else's"),
        (third.id, sealed_for_me.clone(), "about someone else"),
        (999_999_999, sealed_for_me.clone(), "about nobody"),
    ] {
        let response = send_shown_block(&app, &me, person, &sealed).await;
        response.assert_not_found();
        assert!(!response.text().contains("robin"), "{why}");
    }
    assert!(blocks().await?.is_empty());

    // Their account is gone since.
    let id = robin.id;
    robin.delete().await?;
    send_shown_block(&app, &me, id, &sealed_for_me).await.assert_not_found();
    Ok(())
}

/// Their request stays after a block, so without this a second block would look up what they're called now.
#[laravel::test]
async fn sec_8_8_blocking_again_tells_no_new_name(app: Application) -> laravel::Result<()> {
    let me = with_username("samr").await?;
    let mut asker = create!(User::factory() { name: "Old Name", username: "old_name" }).await?;
    ask(&app, &asker, "samr").await;
    let sealed = shown(&app, &me, "/friends", "requests").await[0]["shown"].clone();
    send_block(&app, &me, asker.id).await.assert_redirect_to("/friends");
    update!(asker {
        name: "New Name",
        username: "new_name"
    })
    .await?;

    for unblocked in [false, true] {
        if unblocked {
            unblock(&app, &me, Block::query().first_or_fail().await?.id).await;
        }
        let refused = send_block(&app, &me, asker.id).await;
        refused.assert_not_found();
        assert!(!refused.text().contains("New Name"));

        // An old tab still has the button. It knows them as they were.
        send_shown_block(&app, &me, asker.id, &sealed).await.assert_session_has(
            "status",
            "Old Name is blocked. They can't find you or ask you, and they aren't told.",
        );
        let blocked = shown(&app, &me, "/friends/sharing", "blocked").await;
        assert_eq!(blocked[0]["username"], "old_name");
        assert_eq!(blocked.as_array().map(Vec::len), Some(1));
    }
    Ok(())
}

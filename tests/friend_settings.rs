//! A username of one's own, and what friends see (story 8.1).

mod common;

use app::friends::{friend, friends};
use app::models::{Friendship, User};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use common::friends::{befriend, block, share, with_username};
use common::send;

/// "What friends see", where someone changes all of it (story 8.9).
const SHARING: &str = "/friends/sharing";
const TAKEN: &str = "That username is taken. Try another.";
const RESERVED: &str = "That username can't be used here. Try another.";
const LENGTH: &str = "Use 3 to 20 characters.";
const CHARACTERS: &str = "Use only the letters A to Z, numbers and underscores (_).";

/// Saves the form with the switches as they start, and `changes` on top.
async fn save_from(app: &Application, person: &User, page: &str, changes: Value) -> TestResponse {
    let mut form = json!({ "username": "", "shares_stash": true, "shares_wishlist": true, "shares_notes": false });
    for (field, value) in changes.as_object().cloned().unwrap_or_default() {
        form[field] = value;
    }
    send(app, person, ("PUT", "/friends/settings"), page, form).await
}

async fn save(app: &Application, person: &User, username: &str) -> TestResponse {
    save_from(app, person, SHARING, json!({ "username": username })).await
}

async fn username_of(person: &User) -> laravel::Result<Option<String>> {
    Ok(User::find_or_fail(person.id).await?.username)
}

/// Stash, wishlist and notes.
async fn switches_of(person: &User) -> laravel::Result<(bool, bool, bool)> {
    let now = User::find_or_fail(person.id).await?;
    Ok((now.shares_stash, now.shares_wishlist, now.shares_notes))
}

/// Fails unless the pages for finding someone say nobody is there.
async fn assert_nobody_found(app: &Application, viewer: &User, name: &str) {
    for (page, field, nobody) in [
        (format!("/friends/find?q={name}"), "found", json!([])),
        (format!("/add/{name}"), "person", Value::Null),
    ] {
        app.get(&page)
            .acting_as(viewer)
            .await
            .assert_ok()
            .assert_inertia()
            .equals(field, nobody);
    }
}

#[laravel::test]
async fn story_8_1_no_username_means_not_found(app: Application) -> laravel::Result<()> {
    let hidden = create!(User::factory() { name: "Wren Holloway", email: "wren_h@example.test" }).await?;
    let viewer = with_username("looking").await?;

    // Pick one first, and nothing to share before that. The rest of the app works as before.
    app.get("/friends")
        .acting_as(&hidden)
        .await
        .assert_ok()
        .assert_inertia()
        .equals(
            "settings",
            json!({ "username": null, "shares_stash": true, "shares_wishlist": true, "shares_notes": false }),
        )
        .equals("share_url", Value::Null);
    for page in ["/shelf", "/catalog", "/profile"] {
        app.get(page).acting_as(&hidden).await.assert_ok();
    }

    for name in ["wren", "Wren%20Holloway", "wren_h", "wren_h@example.test", "null"] {
        assert_nobody_found(&app, &viewer, name).await;
        send(
            &app,
            &viewer,
            ("POST", "/friends/requests"),
            "/friends",
            json!({ "username": name }),
        )
        .await;
    }
    assert_eq!(Friendship::query().count().await?, 0);
    app.get(format!("/friends/{}", hidden.id))
        .acting_as(&viewer)
        .await
        .assert_not_found();
    assert!(friends(&viewer).await?.is_empty());
    Ok(())
}

#[laravel::test]
async fn story_8_1_username_rules(app: Application) -> laravel::Result<()> {
    let person = with_username("before").await?;

    for (wrong, message) in [
        ("ab", LENGTH),
        ("a_name_with_21_letter", LENGTH),
        ("sam porter", CHARACTERS),
        ("sam-r", CHARACTERS),
        ("@samr", CHARACTERS),
        ("säm_r", CHARACTERS),
        ("sam\0r", CHARACTERS),
        ("sam%", CHARACTERS),
    ] {
        save(&app, &person, wrong)
            .await
            .assert_redirect_to(SHARING)
            .assert_invalid_messages(&[("username", message)]);
    }
    assert_eq!(username_of(&person).await?.as_deref(), Some("before"));

    for right in ["abc", "a_name_with_20_lette", "___", "007", "Sam_R2"] {
        save(&app, &person, right)
            .await
            .assert_valid(&[])
            .assert_session_has("status", "Your username and what friends see are saved.");
        assert_eq!(username_of(&person).await?.as_deref(), Some(right));
    }

    // Spaces around it are a slip of the thumb.
    save(&app, &person, "  samr ").await.assert_valid(&[]);
    assert_eq!(username_of(&person).await?.as_deref(), Some("samr"));
    Ok(())
}

#[laravel::test]
async fn sec_8_1_nobody_can_look_like_the_app_or_its_owner(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;

    for reserved in [
        "admin",
        "Admin",
        "_ADMIN_",
        "ad_min",
        "admin1",
        "support",
        "bourbon_rack",
        "BourbonRack",
        "the_bourbon_rack",
        "bourbon_rack_team",
    ] {
        save(&app, &person, reserved)
            .await
            .assert_invalid_messages(&[("username", RESERVED)]);
    }
    assert_eq!(username_of(&person).await?, None);

    // A reserved word inside another one is an ordinary name.
    for ordinary in ["badminton", "bourbon_sam", "rack_em_up", "supporter"] {
        save(&app, &person, ordinary).await.assert_valid(&[]);
    }
    Ok(())
}

#[laravel::test]
async fn story_8_1_capitals_do_not_make_it_different(app: Application) -> laravel::Result<()> {
    let first = with_username("SamR").await?;
    let second = with_username("other").await?;

    for same in ["SamR", "samr", "SAMR"] {
        // With a switch changed as well: a refused name saves nothing at all.
        save_from(
            &app,
            &second,
            "/friends",
            json!({ "username": same, "shares_notes": true }),
        )
        .await
        .assert_redirect_to("/friends")
        .assert_invalid_messages(&[("username", TAKEN)]);
    }
    assert_eq!(username_of(&second).await?.as_deref(), Some("other"));
    assert_eq!(switches_of(&second).await?, (true, true, false));

    // It's their own, so writing it another way is fine.
    save(&app, &first, "samr").await.assert_valid(&[]);
    assert_eq!(username_of(&first).await?.as_deref(), Some("samr"));
    Ok(())
}

#[laravel::test]
async fn story_8_1_two_people_take_it_at_the_same_moment(app: Application) -> laravel::Result<()> {
    let (one, other) = (User::factory().create().await?, User::factory().create().await?);
    let (first, second) = laravel::task::join!(save(&app, &one, "samr"), save(&app, &other, "SamR"));

    let mut refused = 0;
    for (person, response) in [(&one, first), (&other, second)] {
        if username_of(person).await?.is_some() {
            response.assert_redirect_to(SHARING).assert_valid(&[]);
        } else {
            response.assert_invalid_messages(&[("username", TAKEN)]);
            refused += 1;
        }
    }
    assert_eq!(refused, 1);
    Ok(())
}

#[laravel::test]
async fn story_8_1_changing_or_removing_it_keeps_friends(app: Application) -> laravel::Result<()> {
    let person = with_username("samr").await?;
    let close = User::factory().create().await?;
    befriend(&person, &close).await?;
    let newcomer = User::factory().create().await?;

    save(&app, &person, "sam_two").await.assert_valid(&[]);
    assert_eq!(friend(&close, person.id).await?.username(), Some("sam_two"));
    // The old name is free for someone else.
    save(&app, &newcomer, "SamR").await.assert_valid(&[]);

    save(&app, &person, "   ")
        .await
        .assert_valid(&[])
        .assert_session_has("status", "Saved. Without a username, nobody can find you or ask you.");
    assert_eq!(username_of(&person).await?, None);
    assert_eq!(friend(&close, person.id).await?.username(), None);
    save(&app, &newcomer, "sam_two").await.assert_valid(&[]);
    Ok(())
}

#[laravel::test]
async fn story_8_1_notes_start_hidden(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    assert_eq!(switches_of(&person).await?, (true, true, false));

    app.get("/friends/sharing")
        .acting_as(&person)
        .await
        .assert_inertia()
        .equals("settings.shares_stash", true)
        .equals("settings.shares_wishlist", true)
        .equals("settings.shares_notes", false);

    // Picking a username doesn't turn them on by itself.
    save(&app, &person, "samr").await.assert_valid(&[]);
    assert_eq!(switches_of(&person).await?, (true, true, false));
    Ok(())
}

#[laravel::test]
async fn story_8_1_each_switch_is_saved_on_its_own(app: Application) -> laravel::Result<()> {
    let mut person = with_username("samr").await?;
    let bystander = with_username("other").await?;

    for (stash, wishlist, notes) in [
        (true, false, false),
        (false, true, false),
        (false, false, true),
        (true, true, true),
        (false, false, false),
    ] {
        share(&mut person, (!stash, !wishlist, !notes)).await?;
        let form = json!({
            "username": "samr", "shares_stash": stash, "shares_wishlist": wishlist, "shares_notes": notes,
        });
        save_from(&app, &person, SHARING, form).await.assert_valid(&[]);
        assert_eq!(switches_of(&person).await?, (stash, wishlist, notes));
    }
    assert_eq!(switches_of(&bystander).await?, (true, true, false));
    Ok(())
}

/// A form only sends the switches that were changed on it. So one that was left open somewhere never shares more again.
#[laravel::test]
async fn sec_8_1_a_missing_switch_stays_as_it_is(app: Application) -> laravel::Result<()> {
    let mut person = with_username("samr").await?;
    for stored in [(false, false, false), (true, true, true), (false, true, false)] {
        share(&mut person, stored).await?;
        let form = json!({ "username": "samr" });
        send(&app, &person, ("PUT", "/friends/settings"), SHARING, form)
            .await
            .assert_valid(&[]);
        assert_eq!(switches_of(&person).await?, stored);
    }

    // The same for the username, also when it was removed since.
    for stored in [Some("samr"), None] {
        update!(person { username: stored }).await?;
        let form = json!({ "keep_username": true, "shares_notes": true });
        send(&app, &person, ("PUT", "/friends/settings"), SHARING, form)
            .await
            .assert_valid(&[]);
        assert_eq!(username_of(&person).await?.as_deref(), stored);
    }
    Ok(())
}

#[laravel::test]
async fn story_8_1_saving_goes_back(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    for page in ["/friends", SHARING, "/add/robin_pours"] {
        save_from(&app, &person, page, json!({ "username": "samr" }))
            .await
            .assert_redirect_to(page);
    }
    Ok(())
}

/// Everything about it is in one place, so the profile page only leads there.
#[laravel::test]
async fn story_8_9_one_page_has_all_of_it(app: Application) -> laravel::Result<()> {
    let mut me = with_username("samr").await?;
    share(&mut me, (true, false, true)).await?;
    let id = block(&me, &with_username("dale_h").await?).await?.id;
    block(&with_username("someone").await?, &me).await?;

    app.get(SHARING)
        .acting_as(&me)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Friends/Sharing")
        .equals(
            "settings",
            json!({ "username": "samr", "shares_stash": true, "shares_wishlist": false, "shares_notes": true }),
        )
        .equals("blocked", json!([{ "id": id, "username": "dale_h" }]));
    app.get("/profile")
        .acting_as(&me)
        .await
        .assert_ok()
        .assert_inertia()
        .missing("settings");
    app.get("/friends")
        .acting_as(&me)
        .await
        .assert_ok()
        .assert_inertia()
        .missing("blocked");
    Ok(())
}

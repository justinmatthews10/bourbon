//! What one person can send or store at most, and ids that can't exist.

mod common;

use app::models::{BottleStatus, FlavorTag, Product};
use app::stash::{NewBottles, bottles};
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use serde_json::{Value, json};

use common::{add_bottles, person_and_bourbon, send, send_rating};

/// One more than a database id can be, and the most a `u64` can hold.
const IMPOSSIBLE: [u64; 2] = [1 << 63, u64::MAX];

#[laravel::test]
async fn sec_a_rating_has_no_more_flavors_than_there_are(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let path = format!("/catalog/{}/tastings", product.id);
    let all = FlavorTag::query().pluck(FlavorTag::id).await?;
    let mut too_many = all.clone();
    too_many.push(all[0]);

    for wrong in [too_many, vec![all[0]; 60_000], vec![IMPOSSIBLE[1]]] {
        send_rating(&app, &person, "POST", &path, json!({ "flavor_tags": wrong }))
            .await
            .assert_invalid_messages(&[("flavor_tags", "Choose flavors from the list.")]);
    }
    assert_eq!(person.tastings().count().await?, 0);

    send_rating(&app, &person, "POST", &path, json!({ "flavor_tags": all })).await;
    assert_eq!(person.tastings().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn sec_adding_and_rating_share_a_limit_per_person(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let (friend, _) = person_and_bourbon().await?;
    app.freeze_time();
    let shelf = format!("/catalog/{}/shelf", product.id);
    let tastings = format!("/catalog/{}/tastings", product.id);
    let add = async |person| send(&app, person, ("POST", &shelf), "/catalog", json!({ "state": "owned" })).await;

    for _ in 0..30 {
        add(&person).await.assert_redirect();
        send_rating(&app, &person, "POST", &tastings, json!({}))
            .await
            .assert_redirect();
    }
    add(&person).await.assert_status(429);
    send_rating(&app, &person, "POST", &tastings, json!({}))
        .await
        .assert_status(429);
    assert_eq!(person.bottles().count().await?, 30);
    add(&friend).await.assert_redirect();
    Ok(())
}

#[laravel::test]
async fn sec_the_bottles_of_one_bourbon_come_in_pages(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let dozen = NewBottles {
        count: 12,
        ..NewBottles::default()
    };
    let added = add_bottles(&person, &product, &dozen).await?;
    bottles::open(&person, added[3].id, date(2026, 4, 1)).await?;
    bottles::finish(&person, added[5].id, BottleStatus::Sealed, date(2026, 4, 2)).await?;
    bottles::finish(&person, added[4].id, BottleStatus::Sealed, date(2026, 4, 3)).await?;

    // Open first, then sealed with the newest on top, then finished with the latest on top.
    let mut expected = vec![added[3].id];
    expected.extend(added.iter().rev().map(|bottle| bottle.id).filter(|id| {
        let moved = [added[3].id, added[4].id, added[5].id];
        !moved.contains(id)
    }));
    expected.extend([added[4].id, added[5].id]);
    let shows = async |query: &str, page: u64, ids: &[u64]| {
        app.get(format!("/catalog/{}{query}", product.id))
            .acting_as(&person)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("mine.sealed", 9)
            .equals("mine.open", 1)
            .equals("mine.finished", 2)
            .equals("mine.page", page)
            .equals("mine.last_page", 2)
            .satisfies("mine.bottles", |bottles: Vec<Value>| {
                bottles.iter().map(|bottle| bottle["id"].clone()).collect::<Vec<_>>() == *json!(ids).as_array().unwrap()
            });
    };
    shows("", 1, &expected[..10]).await;
    shows("?bottles=2", 2, &expected[10..]).await;
    // Past the end is the last page there is.
    shows("?bottles=9", 2, &expected[10..]).await;
    Ok(())
}

#[laravel::test]
async fn sec_an_id_that_cannot_exist_is_not_found(app: Application) -> laravel::Result<()> {
    let (person, _) = person_and_bourbon().await?;
    let rating = json!({ "stars": "4", "tasted_on": "2026-03-07" });
    for id in IMPOSSIBLE
        .map(|id| id.to_string())
        .iter()
        .map(String::as_str)
        .chain(["-1", "0"])
    {
        for path in [
            format!("/catalog/{id}"),
            format!("/catalog/{id}/shelf/create"),
            format!("/bottles/{id}/edit"),
            format!("/tastings/{id}/edit"),
        ] {
            app.get(&path).acting_as(&person).await.assert_not_found();
        }
        for (method, path, form) in [
            ("POST", format!("/catalog/{id}/shelf"), json!({ "state": "owned" })),
            ("DELETE", format!("/catalog/{id}/shelf"), json!({ "shown": "owned" })),
            ("POST", format!("/catalog/{id}/tastings"), rating.clone()),
            ("PUT", format!("/bottles/{id}"), json!({})),
            ("DELETE", format!("/bottles/{id}"), json!({})),
            (
                "PUT",
                format!("/bottles/{id}/status"),
                json!({ "status": "open", "shown": "sealed", "on": "2026-04-01" }),
            ),
            ("DELETE", format!("/bottles/{id}/status"), json!({ "shown": "open" })),
            ("PUT", format!("/tastings/{id}"), rating.clone()),
            ("DELETE", format!("/tastings/{id}"), json!({})),
        ] {
            send(&app, &person, (method, &path), "/shelf", form)
                .await
                .assert_not_found();
        }
    }
    Ok(())
}

#[laravel::test]
async fn sec_an_id_that_cannot_exist_on_a_form_gets_an_answer(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let bottle = add_bottles(&person, &product, &NewBottles::default()).await?.remove(0);
    let shelf = format!("/catalog/{}/shelf", product.id);
    let tastings = format!("/catalog/{}/tastings", product.id);
    let edit = format!("/bottles/{}", bottle.id);
    let message = ("release_id", "Choose a release from the list, or none.");

    for id in IMPOSSIBLE {
        let form = json!({ "state": "owned", "release_id": id, "shown_version": bottle.updated_at });
        for (method, path) in [("POST", &shelf), ("PUT", &edit)] {
            send(&app, &person, (method, path), "/shelf", form.clone())
                .await
                .assert_invalid_messages(&[message]);
        }
        send_rating(&app, &person, "POST", &tastings, json!({ "release_id": id }))
            .await
            .assert_invalid_messages(&[message]);
        send_rating(&app, &person, "POST", &tastings, json!({ "shown_newest": id }))
            .await
            .assert_redirect();
        send(
            &app,
            &person,
            ("POST", &shelf),
            "/shelf",
            json!({ "state": "owned", "shown_newest": id }),
        )
        .await
        .assert_redirect();
        let photo = ("PUT", &*format!("{edit}/photo"));
        send(
            &app,
            &person,
            photo,
            "/shelf",
            json!({ "upload": id, "shown_photo": id }),
        )
        .await
        .assert_invalid_messages(&[("photo", "The photo didn't arrive in time. Add it again.")]);
    }
    assert_eq!(person.bottles().count().await?, 1);
    assert_eq!(Product::find_or_fail(product.id).await?.id, product.id);
    Ok(())
}

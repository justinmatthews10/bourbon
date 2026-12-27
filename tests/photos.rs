//! Story 2.6 on the server, against the storage stand-in from compose.yaml. `tests/photo_files.rs` is about cleaning up.

mod common;

use app::models::{Photo, Product, User};
use app::photos::{self, Attached, Flaw};
use laravel::http::client;
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use common::photos::{PICTURE, add_photo, files, put, start_upload, upload, with_place};
use common::{add_one, assert_not_found, person_and_bourbon, send};

const DIDNT_ARRIVE: &str = "The photo didn't arrive in time. Add it again.";

#[laravel::test]
async fn story_2_6_only_owner_sees(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let bottle = add_one(&person, &product).await?;
    let friend = User::factory().create().await?;
    add_one(&friend, &product).await?;
    let photo = add_photo(&person, &bottle).await?;
    let (page, edit) = (
        format!("/catalog/{}", product.id),
        format!("/bottles/{}/edit", bottle.id),
    );

    let mut link = String::new();
    app.get(&page)
        .acting_as(&person)
        .await
        .assert_inertia()
        .equals("product.photo_url", Value::Null)
        .equals("mine.bottles.0.photo.id", photo.id)
        .satisfies("mine.bottles.0.photo.url", |url: String| {
            link = url;
            true
        });
    app.get(&edit)
        .acting_as(&person)
        .await
        .assert_inertia()
        .equals("bottle.photo.id", photo.id);
    app.get("/shelf")
        .acting_as(&person)
        .await
        .assert_inertia()
        .satisfies("bourbons.data.0.my_photo_url", |url: String| url.contains(&photo.name));

    // The catalog has its own pictures, so it doesn't hand out a link nobody sees.
    app.get("/catalog")
        .acting_as(&person)
        .await
        .assert_inertia()
        .satisfies("mine", |mine: Value| {
            !mine.to_string().contains(&photo.name) && mine.to_string().contains("sealed")
        });

    let shown = client::get(&link).await?;
    assert_eq!((shown.status().as_u16(), shown.bytes().as_ref()), (200, PICTURE));
    // Without its signature, or with a changed one, the address shows nothing.
    let bare = link.split('?').next().unwrap_or_default();
    assert_eq!(client::get(bare).await?.status(), 403);
    assert_eq!(
        client::get(link.replace("Signature=", "Signature=0")).await?.status(),
        403
    );

    // Someone else with the same bourbon.
    app.get(&page)
        .acting_as(&friend)
        .await
        .assert_dont_see(&photo.name)
        .assert_inertia()
        .equals("mine.bottles.0.photo", Value::Null);
    app.get("/shelf")
        .acting_as(&friend)
        .await
        .assert_inertia()
        .equals("bourbons.data.0.my_photo_url", Value::Null);
    app.get(&edit).acting_as(&friend).await.assert_not_found();
    Ok(())
}

/// Links are made for one page view.
#[laravel::test]
async fn story_2_6_a_photo_shows_on_its_own_bourbon_only(app: Application) -> laravel::Result<()> {
    let (person, with_photo) = person_and_bourbon().await?;
    let without = Product::factory().approved().create().await?;
    add_one(&person, &without).await?;
    add_photo(&person, &add_one(&person, &with_photo).await?).await?;

    app.get("/shelf")
        .acting_as(&person)
        .await
        .assert_inertia()
        .satisfies("bourbons.data", |bourbons: Vec<Value>| {
            let mut shown = bourbons.iter().filter(|bourbon| !bourbon["my_photo_url"].is_null());
            bourbons.len() == 2 && shown.next().is_some_and(|one| one["id"] == with_photo.id) && shown.next().is_none()
        });
    Ok(())
}

#[laravel::test]
async fn sec_photo_links_run_out(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let bottle = add_one(&person, &product).await?;
    let photo = add_photo(&person, &bottle).await?;
    app.get(format!("/catalog/{}", product.id))
        .acting_as(&person)
        .await
        .assert_inertia()
        .satisfies("mine.bottles.0.photo.url", |url: String| {
            let lasts = url.split('&').find_map(|part| part.strip_prefix("X-Amz-Expires="));
            lasts
                .and_then(|seconds| seconds.parse().ok())
                .is_some_and(|seconds: u32| (1..=900).contains(&seconds))
        });
    // 40 random letters and digits: no name, number or date in it.
    assert_eq!(photo.name.len(), 40);
    assert!(photo.name.chars().all(|letter| letter.is_ascii_alphanumeric()));
    Ok(())
}

#[laravel::test]
async fn sec_photo_of_someone_else_is_404(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let bottle = add_one(&person, &product).await?;
    let photo = add_photo(&person, &bottle).await?;
    let friend = User::factory().create().await?;
    let friends_bottle = add_one(&friend, &product).await?;
    let friends_upload = upload(&friend, &friends_bottle, PICTURE).await?;
    let path = format!("/bottles/{}/photo", bottle.id);

    let uploads = format!("{path}/uploads");
    for (method, path, form) in [
        ("POST", uploads.as_str(), json!({ "size": 1000 })),
        (
            "PUT",
            &path,
            json!({ "upload": friends_upload.id, "shown_photo": photo.id }),
        ),
        ("DELETE", &path, json!({ "shown_photo": photo.id })),
        ("DELETE", "/bottles/99999999999999999999/photo", json!({})),
    ] {
        send(&app, &friend, (method, path), "/shelf", form)
            .await
            .assert_not_found();
    }
    assert_not_found(photos::start_upload(&friend, bottle.id, 1000).await);

    // Someone else's upload can't be taken over either.
    let form = json!({ "upload": friends_upload.id, "shown_photo": photo.id });
    send(&app, &person, ("PUT", &path), "/shelf", form)
        .await
        .assert_invalid_messages(&[("photo", DIDNT_ARRIVE)]);
    assert_eq!(Photo::find_or_fail(photo.id).await?.bottle_id, Some(bottle.id));
    Ok(())
}

#[laravel::test]
async fn sec_photo_routes_need_the_person_shown(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let bottle = add_one(&person, &product).await?;
    let path = format!("/bottles/{}/photo", bottle.id);

    for request in [app.post(format!("{path}/uploads")), app.put(&path), app.delete(&path)] {
        // No page said whose it was.
        request
            .acting_as(&person)
            .form([("size", "1000"), ("upload", "1")])
            .await
            .assert_redirect_to("/shelf");
    }
    assert_eq!(Photo::query().count().await?, 0);
    Ok(())
}

/// Storage itself turns away anything but the one file the address was made for.
#[laravel::test]
async fn sec_upload_address_takes_one_type_and_size(_app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let bottle = add_one(&person, &product).await?;
    let url = start_upload(&person, &bottle, PICTURE).await?.address.url;

    let longer = [PICTURE, b"!"].concat();
    let elsewhere = url.replace("photo-uploads", "photos");
    for (url, content_type, file) in [
        (&url, "text/html", PICTURE),
        (&url, "image/jpeg", &longer),
        (&url, "image/jpeg", &PICTURE[1..]),
        (&elsewhere, "image/jpeg", PICTURE),
    ] {
        assert_eq!(put(url, content_type, file).await?.status(), 403);
    }
    assert_eq!(put(&url, "image/jpeg", PICTURE).await?.status(), 200);
    Ok(())
}

#[laravel::test]
async fn sec_upload_rejects_non_image_signature(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let bottle = add_one(&person, &product).await?;
    let shown = add_photo(&person, &bottle).await?;
    let path = format!("/bottles/{}/photo", bottle.id);

    for file in [b"<script>alert(1)</script>".as_slice(), &PICTURE[..200]] {
        let upload = upload(&person, &bottle, file).await?;
        let refused = Photo::find_or_fail(upload.id).await?;
        let form = json!({ "upload": upload.id, "shown_photo": shown.id });
        send(&app, &person, ("PUT", &path), "/shelf", form)
            .await
            .assert_invalid_messages(&[(
                "photo",
                "That file isn't a photo we can show, so it wasn't saved. Try another one.",
            )]);
        photos::clean_up().await?;
        assert_eq!(files(&refused).await?, (false, false));
    }
    // The photo that was there stays.
    assert!(files(&shown).await?.1);
    assert_eq!(Photo::find_or_fail(shown.id).await?.bottle_id, Some(bottle.id));
    Ok(())
}

/// The page takes the place out before it sends anything (e2e/story-2-6-photos.spec.ts). This is for one that doesn't.
#[laravel::test]
async fn story_2_6_exif_stripped(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let bottle = add_one(&person, &product).await?;
    let upload = upload(&person, &bottle, &with_place()).await?;
    let refused = Photo::find_or_fail(upload.id).await?;

    let path = format!("/bottles/{}/photo", bottle.id);
    send(&app, &person, ("PUT", &path), "/shelf", json!({ "upload": upload.id }))
        .await
        .assert_invalid_messages(&[(
            "photo",
            "That photo still had hidden data in it, like where it was taken, so it wasn't saved.",
        )]);
    photos::clean_up().await?;
    assert_eq!(files(&refused).await?, (false, false));
    Ok(())
}

#[laravel::test]
async fn story_2_6_add_replace_and_remove(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let bottle = add_one(&person, &product).await?;
    let (path, page) = (
        format!("/bottles/{}/photo", bottle.id),
        format!("/catalog/{}", product.id),
    );
    let save = async |form: Value| send(&app, &person, ("PUT", &path), &page, form).await;

    let first = upload(&person, &bottle, PICTURE).await?.id;
    // The second time is a double tap.
    for _ in 0..2 {
        save(json!({ "upload": first }))
            .await
            .assert_redirect_to(&page)
            .assert_session_has("status", "Your photo is saved.");
    }
    let second = upload(&person, &bottle, PICTURE).await?.id;
    save(json!({ "upload": second, "shown_photo": first }))
        .await
        .assert_session_has("status", "Your photo is saved.");
    let on_bottle = Photo::query().filter(Photo::bottle_id.eq(bottle.id));
    assert_eq!(on_bottle.pluck(Photo::id).await?, vec![second]);

    // An old tab, that still shows the first one.
    let third = upload(&person, &bottle, PICTURE).await?.id;
    save(json!({ "upload": third, "shown_photo": first }))
        .await
        .assert_session_has(
            "status",
            "This bottle's photo changed after you opened the page, so yours wasn't saved. This is how it is now.",
        );
    for (shown, status) in [
        (
            first,
            "This bottle's photo changed after you opened the page, so nothing was removed. This is how it is now.",
        ),
        (second, "The photo is removed."),
        (
            second,
            "This bottle's photo changed after you opened the page, so nothing was removed. This is how it is now.",
        ),
    ] {
        send(&app, &person, ("DELETE", &path), &page, json!({ "shown_photo": shown }))
            .await
            .assert_redirect_to(&page)
            .assert_session_has("status", status);
    }
    Ok(())
}

#[laravel::test]
async fn story_2_6_upload_has_to_arrive_in_time(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let bottle = add_one(&person, &product).await?;
    let attach = async |id: u64| photos::attach(&person, bottle.id, id, None).await;

    // The address was used for nothing.
    let nothing = start_upload(&person, &bottle, PICTURE).await?;
    assert_eq!(attach(nothing.id).await?, Attached::NotArrived);
    assert_eq!(attach(nothing.id + 1000).await?, Attached::NotArrived);

    app.freeze_time();
    let late = upload(&person, &bottle, PICTURE).await?;
    let in_time = upload(&person, &bottle, with_place().as_slice()).await?;
    app.travel(299.seconds());
    assert_eq!(attach(in_time.id).await?, Attached::Refused(Flaw::HiddenData));
    app.travel(1.seconds());
    assert_eq!(attach(late.id).await?, Attached::NotArrived);
    Ok(())
}

#[laravel::test]
async fn sec_photo_uploads_are_limited(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let bottle = add_one(&person, &product).await?;
    let path = format!("/bottles/{}/photo/uploads", bottle.id);
    let ask = async |size: i64| send(&app, &person, ("POST", &path), "/shelf", json!({ "size": size })).await;

    for size in [0, 2_000_001] {
        ask(size)
            .await
            .assert_invalid_messages(&[("size", "That photo is too big. Try another one.")]);
    }
    app.freeze_time();
    for _ in 0..100 {
        ask(photos::MOST_BYTES).await.assert_redirect_to("/shelf");
    }
    assert_eq!(Photo::query().count().await?, 100);
    ask(1000)
        .await
        .assert_invalid_messages(&[("photo", "That's a lot of photos at once. Try again in 36 seconds.")]);
    assert_eq!(Photo::query().count().await?, 100);
    Ok(())
}

fn app_without_bucket() -> Application {
    app::testing::configure().with_env("AWS_BUCKET", "").create()
}

fn app_without_key() -> Application {
    app::testing::configure().with_env("AWS_ACCESS_KEY_ID", "").create()
}

fn app_without_secret() -> Application {
    app::testing::configure().with_env("AWS_SECRET_ACCESS_KEY", "").create()
}

/// A setting can also go missing later, so there's a photo already.
async fn assert_works_without_storage(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let bottle = add_one(&person, &product).await?;
    create!(Photo {
        user_id: person.id,
        bottle_id: bottle.id,
        name: "from-before",
    })
    .await?;
    for (page, its_photo) in [
        (format!("/catalog/{}", product.id), "mine.bottles.0.photo"),
        (format!("/bottles/{}/edit", bottle.id), "bottle.photo"),
        ("/shelf".to_owned(), "bourbons.data.0.my_photo_url"),
    ] {
        app.get(page)
            .acting_as(&person)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("photos", Value::Null)
            .equals(its_photo, Value::Null);
    }
    let path = format!("/bottles/{}/photo/uploads", bottle.id);
    send(&app, &person, ("POST", &path), "/shelf", json!({ "size": 1000 }))
        .await
        .assert_not_found();
    common::remove(&person, &bottle).await?;
    photos::clean_up().await?;
    Ok(())
}

/// As on staging, which has no storage settings yet.
#[laravel::test(app = app_without_bucket)]
async fn story_2_6_works_without_storage(app: Application) -> laravel::Result<()> {
    assert_works_without_storage(app).await
}

#[laravel::test(app = app_without_key)]
async fn story_2_6_works_without_a_storage_key(app: Application) -> laravel::Result<()> {
    assert_works_without_storage(app).await
}

#[laravel::test(app = app_without_secret)]
async fn story_2_6_works_without_a_storage_secret(app: Application) -> laravel::Result<()> {
    assert_works_without_storage(app).await
}

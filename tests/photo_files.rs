//! No photo's file outlives its bottle or its person (stories 2.6 and 0.3).

mod common;

use app::models::{Bottle, Photo, User};
use app::photos::{self, Attached};
use laravel::model::create;
use laravel::prelude::*;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::json;

use common::photos::{PICTURE, add_photo, files, put, start_upload, upload};
use common::{PASSWORD, add_one, person_and_bourbon, remove, send, user_with_password};

const GONE: (bool, bool) = (false, false);
const ONLY_CHECKED: (bool, bool) = (false, true);

async fn rows() -> laravel::Result<u64> {
    Photo::query().count().await
}

#[laravel::test]
async fn story_2_6_replaced_and_removed_files_are_deleted(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let bottle = add_one(&person, &product).await?;
    app.freeze_second();
    let first = add_photo(&person, &bottle).await?;
    let upload = upload(&person, &bottle, PICTURE).await?;
    photos::attach(&person, bottle.id, upload.id, Some(first.id)).await?;
    let second = Photo::find_or_fail(upload.id).await?;
    photos::clean_up().await?;
    assert_eq!(files(&first).await?, GONE);
    assert!(files(&second).await?.1);

    // The upload address works a while longer, so its row waits, and so does a file someone sends there again.
    assert_eq!(rows().await?, 2);
    app.travel(15.minutes());
    photos::clean_up().await?;
    assert_eq!(rows().await?, 2);
    app.travel(1.seconds());
    photos::clean_up().await?;
    assert_eq!((rows().await?, files(&second).await?), (1, ONLY_CHECKED));
    assert_eq!(Photo::find_or_fail(second.id).await?.upload_until, None);

    assert!(photos::remove(&person, bottle.id, Some(second.id)).await?);
    photos::clean_up().await?;
    assert_eq!((rows().await?, files(&second).await?), (0, GONE));
    Ok(())
}

#[laravel::test]
async fn story_2_6_unfinished_upload_is_deleted(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let bottle = add_one(&person, &product).await?;
    app.freeze_second();
    let upload = upload(&person, &bottle, PICTURE).await?;
    let photo = Photo::find_or_fail(upload.id).await?;

    // Not while it can still be used.
    app.travel(15.minutes());
    photos::clean_up().await?;
    assert_eq!(files(&photo).await?, (true, false));
    app.travel(1.seconds());
    app.tick("clean-up-photos").await?;
    assert_eq!((rows().await?, files(&photo).await?), (0, GONE));
    Ok(())
}

/// What's shown is the copy that was checked. The upload address can still take another file afterwards.
#[laravel::test]
async fn sec_photo_cannot_be_swapped_after_the_check(_app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let bottle = add_one(&person, &product).await?;
    let upload = start_upload(&person, &bottle, PICTURE).await?;
    put(&upload.address.url, "image/jpeg", PICTURE).await?;
    assert_eq!(
        photos::attach(&person, bottle.id, upload.id, None).await?,
        Attached::Done
    );

    let other = vec![b'x'; PICTURE.len()];
    assert_eq!(put(&upload.address.url, "image/jpeg", &other).await?.status(), 200);
    let photo = Photo::find_or_fail(upload.id).await?;
    let shown = storage::disk("s3")?.get(&format!("photos/{}.jpg", photo.name)).await?;
    assert_eq!(shown.as_ref(), PICTURE);
    Ok(())
}

#[laravel::test]
async fn story_2_6_removed_bottle_takes_its_photo_along(_app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let (bottle, kept) = (add_one(&person, &product).await?, add_one(&person, &product).await?);
    let (photo, kept_photo) = (add_photo(&person, &bottle).await?, add_photo(&person, &kept).await?);

    remove(&person, &bottle).await?;
    photos::clean_up().await?;
    assert_eq!(files(&photo).await?, GONE);
    assert!(files(&kept_photo).await?.1);
    Ok(())
}

#[laravel::test]
async fn story_0_3_deletes_everything_incl_r2(app: Application) -> laravel::Result<()> {
    let (friend, product) = person_and_bourbon().await?;
    let person = user_with_password("sam@example.test").await?;
    let photo = add_photo(&person, &add_one(&person, &product).await?).await?;
    let friends = add_photo(&friend, &add_one(&friend, &product).await?).await?;
    let unfinished = upload(&person, &add_one(&person, &product).await?, PICTURE).await?;
    let unfinished = Photo::find_or_fail(unfinished.id).await?;

    app.post("/profile/delete")
        .acting_as(&person)
        .form([("shown_email", person.email.as_str()), ("password", PASSWORD)])
        .await
        .assert_redirect_to("/login");

    assert!(User::find(person.id).await?.is_none());
    assert_eq!(Bottle::query().pluck(Bottle::user_id).await?, vec![friend.id]);
    photos::clean_up().await?;
    assert_eq!((files(&photo).await?, files(&unfinished).await?), (GONE, GONE));
    assert!(files(&friends).await?.1);
    // What's left until the upload addresses run out says nothing about anyone.
    app.travel(16.minutes());
    photos::clean_up().await?;
    assert_eq!(Photo::query().pluck(Photo::id).await?, vec![friends.id]);
    Ok(())
}

fn app_with_storage_down() -> Application {
    // Nothing listens there.
    app::testing::configure()
        .with_env("AWS_ENDPOINT", "http://127.0.0.1:9")
        .create()
}

#[laravel::test(app = app_with_storage_down)]
async fn story_2_6_storage_down_is_tried_again_later(app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let bottle = add_one(&person, &product).await?;
    let photo = create!(Photo {
        user_id: person.id,
        bottle_id: bottle.id,
        name: "made-up"
    })
    .await?;
    let page = format!("/catalog/{}", product.id);

    let path = format!("/bottles/{}/photo", bottle.id);
    send(
        &app,
        &person,
        ("DELETE", &path),
        &page,
        json!({ "shown_photo": photo.id }),
    )
    .await
    .assert_session_has("status", "The photo is removed.");
    app.get(&page).acting_as(&person).await.assert_ok();

    // The row stays until the file is gone, so the next round knows what to delete.
    assert!(photos::clean_up().await.is_err());
    let left = Photo::find_or_fail(photo.id).await?;
    assert_eq!((left.user_id, left.bottle_id), (None, None));

    // Saving one says so and changes nothing. The same upload can be saved once storage is back.
    let until: Timestamp = (laravel::now() + 5.minutes()).into();
    let waiting = create!(Photo {
        user_id: person.id,
        name: "waiting",
        upload_until: until
    })
    .await?;
    send(&app, &person, ("PUT", &path), &page, json!({ "upload": waiting.id }))
        .await
        .assert_status(500);
    assert_eq!(Photo::find_or_fail(waiting.id).await?.user_id, Some(person.id));
    Ok(())
}

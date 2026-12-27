use app::models::{Bottle, Photo, User};
use app::photos::{self, Attached, Upload};
use laravel::http::client::{self, Response};
use laravel::storage;

/// A small made-up picture, drawn in a browser. It holds nothing but the picture.
pub const PICTURE: &[u8] = include_bytes!("../fixtures/photos/bottle.jpg");

/// The picture as a phone would save it: with the place it was taken in it.
pub fn with_place() -> Vec<u8> {
    let place = b"Exif\0\0GPS 38.0406 -84.5037";
    let length = u16::try_from(place.len() + 2).unwrap_or_default().to_be_bytes();
    [&PICTURE[..2], &[0xFF, 0xE1], &length, place, &PICTURE[2..]].concat()
}

pub async fn start_upload(person: &User, bottle: &Bottle, file: &[u8]) -> laravel::Result<Upload> {
    photos::start_upload(person, bottle.id, i64::try_from(file.len())?).await
}

/// Sends a file to the address, the way the browser does.
pub async fn put(url: &str, content_type: &str, file: &[u8]) -> laravel::Result<Response> {
    Ok(client::put(url).body(file.to_vec(), content_type).await?)
}

/// Everything up to the last step: the file is in storage, and not on the bottle yet.
pub async fn upload(person: &User, bottle: &Bottle, file: &[u8]) -> laravel::Result<Upload> {
    let upload = start_upload(person, bottle, file).await?;
    let answer = put(&upload.address.url, "image/jpeg", file).await?;
    assert_eq!(answer.status(), 200, "{}", answer.text());
    Ok(upload)
}

/// Puts a photo on a bottle that has none.
pub async fn add_photo(person: &User, bottle: &Bottle) -> laravel::Result<Photo> {
    let upload = upload(person, bottle, PICTURE).await?;
    let attached = photos::attach(person, bottle.id, upload.id, None).await?;
    assert_eq!(attached, Attached::Done);
    Photo::find_or_fail(upload.id).await
}

/// Whether storage has the uploaded file and the checked one.
pub async fn files(photo: &Photo) -> laravel::Result<(bool, bool)> {
    let disk = storage::disk("s3")?;
    Ok((
        disk.exists(&format!("photo-uploads/{}.jpg", photo.name)).await?,
        disk.exists(&format!("photos/{}.jpg", photo.name)).await?,
    ))
}

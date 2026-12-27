//! People's own photos of their bottles: one per bottle, for its owner only (story 2.6).
//!
//! 1. `start_upload` makes a row and an address where the browser puts the file, straight into storage.
//! 2. `attach` checks what arrived, keeps a copy of exactly what was checked, and puts it on the bottle.
//! 3. `clean_up` deletes the files of every row that no bottle uses. A row goes only after its files are gone, so when
//!    storage is down nothing is forgotten: the next round tries again.

mod clean_up;
mod files;
mod jpeg;

use std::collections::HashMap;

use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{Bottle, Photo, Product, User};
use crate::stash::{bottles, lock};
pub use clean_up::{clean_up, clean_up_soon};
pub use files::{MOST_BYTES, UploadAddress, allowed_source, enabled};
pub use jpeg::Flaw;

/// What the page needs to send a file.
#[derive(Serialize)]
pub struct Upload {
    pub id: u64,
    #[serde(flatten)]
    pub address: UploadAddress,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Attached {
    Done,
    /// The bottle has another photo than the page showed, or none any more.
    Changed,
    /// Nothing arrived, it was too big, or it took too long.
    NotArrived,
    Refused(Flaw),
}

/// A photo as its owner's pages show it.
#[derive(Clone, Debug, Serialize)]
pub struct PhotoLink {
    pub id: u64,
    pub url: String,
}

/// Lets the person send one file of `size` bytes. It isn't on the bottle until `attach`.
pub async fn start_upload(user: &User, bottle_id: u64, size: i64) -> laravel::Result<Upload> {
    user.bottles().find_or_fail(bottle_id).await?;
    let photo = create!(Photo {
        user_id: user.id,
        name: laravel::str::random(40),
        upload_until: Timestamp::from(laravel::now() + files::UPLOAD_MINUTES.minutes()),
    })
    .await?;
    let address = files::upload_address(&photo, size).await?;
    Ok(Upload { id: photo.id, address })
}

/// Puts an uploaded file on the bottle, in place of the photo the page showed. A file with a flaw is deleted.
pub async fn attach(user: &User, bottle_id: u64, upload_id: u64, shown: Option<u64>) -> laravel::Result<Attached> {
    user.bottles().find_or_fail(bottle_id).await?;
    let photo = match waiting(user, bottle_id, upload_id).await? {
        Ok(photo) => photo,
        Err(answer) => return Ok(answer),
    };
    let Some(file) = files::read_upload(&photo).await? else {
        return Ok(Attached::NotArrived);
    };
    if let Err(flaw) = jpeg::check(file.clone()).await? {
        give_up(user, photo.id).await?;
        clean_up_soon();
        return Ok(Attached::Refused(flaw));
    }
    // A copy, because the upload address still works: what's shown must be what was checked.
    files::keep(&photo, file).await?;

    let attached = db::transaction(async |_| {
        lock::bottle(user, bottle_id).await?;
        let mut photo = match waiting(user, bottle_id, upload_id).await? {
            Ok(photo) => photo,
            Err(answer) => return Ok(answer),
        };
        let current = of_bottle(user, bottle_id).await?.map(|photo| photo.id);
        if current != shown {
            give_up(user, upload_id).await?;
            return Ok(Attached::Changed);
        }
        if let Some(current) = current {
            give_up(user, current).await?;
        }
        update!(photo { bottle_id: bottle_id }).await?;
        Ok(Attached::Done)
    })
    .await?;
    clean_up_soon();
    Ok(attached)
}

/// The person's upload if it can still go on the bottle, or else what to answer.
async fn waiting(user: &User, bottle_id: u64, upload_id: u64) -> laravel::Result<Result<Photo, Attached>> {
    // It comes from a form, so it can be one the database can't even hold.
    let photo = match i64::try_from(upload_id) {
        Ok(_) => user.photos().find(upload_id).await?,
        Err(_) => None,
    };
    let Some(photo) = photo else {
        return Ok(Err(Attached::NotArrived));
    };
    if photo.bottle_id == Some(bottle_id) {
        // The same form sent twice: the first time did it.
        return Ok(Err(Attached::Done));
    }
    let in_time = photo.upload_until.is_some_and(|until| until > laravel::now().into());
    Ok(if photo.bottle_id.is_none() && in_time {
        Ok(photo)
    } else {
        Err(Attached::NotArrived)
    })
}

/// Takes the photo off the bottle and deletes it. `false` if it isn't the one the page showed any more.
pub async fn remove(user: &User, bottle_id: u64, shown: Option<u64>) -> laravel::Result<bool> {
    let removed = db::transaction(async |_| {
        lock::bottle(user, bottle_id).await?;
        match of_bottle(user, bottle_id).await? {
            Some(photo) if Some(photo.id) == shown => {
                give_up(user, photo.id).await?;
                Ok(true)
            }
            _ => Ok(false),
        }
    })
    .await?;
    clean_up_soon();
    Ok(removed)
}

/// For a bottle that's about to be deleted. Call it inside that transaction, and `clean_up_soon` after it.
pub async fn leave_bottle(user: &User, bottle_id: u64) -> laravel::Result<()> {
    match of_bottle(user, bottle_id).await? {
        Some(photo) => give_up(user, photo.id).await,
        None => Ok(()),
    }
}

async fn of_bottle(user: &User, bottle_id: u64) -> laravel::Result<Option<Photo>> {
    user.photos().filter(Photo::bottle_id.eq(bottle_id)).first().await
}

/// Makes the photo nobody's, so it's never shown or used again. `clean_up` does the rest.
async fn give_up(user: &User, photo_id: u64) -> laravel::Result<()> {
    if let Some(mut photo) = user.photos().find(photo_id).await? {
        update!(photo {
            user_id: None,
            bottle_id: None
        })
        .await?;
    }
    Ok(())
}

/// Links to the photos of these bottles, by bottle.
pub async fn of_bottles(user: &User, bottle_ids: &[u64]) -> laravel::Result<HashMap<u64, PhotoLink>> {
    let mut links = HashMap::new();
    if !enabled() || bottle_ids.is_empty() {
        return Ok(links);
    }
    let on_these = Photo::bottle_id.is_in(bottle_ids.iter().copied());
    for photo in user.photos().filter(on_these).get().await? {
        if let Some(bottle_id) = photo.bottle_id {
            let url = files::link(&photo.name).await?;
            links.insert(bottle_id, PhotoLink { id: photo.id, url });
        }
    }
    Ok(links)
}

/// A link to one photo for each of these bourbons that has any: of an open bottle first, then a sealed one, then the
/// newest.
pub async fn of_bourbons(user: &User, product_ids: &[u64]) -> laravel::Result<HashMap<u64, String>> {
    let mut links = HashMap::new();
    if !enabled() || product_ids.is_empty() {
        return Ok(links);
    }
    let shown = user
        .photos()
        .join("bottles", Photo::bottle_id.eq(Bottle::id) & Bottle::user_id.eq(user.id))
        .filter(Bottle::product_id.eq(Product::id))
        .order_by(bottles::open_first())
        .order_by(Photo::id.desc())
        .limit(1)
        .select_column(Photo::name);
    let photos: Vec<(u64, Option<String>)> = db::table("products")
        .filter(Product::id.is_in(product_ids.iter().copied()))
        .select((Product::id, shown.alias("photo")))
        .get()
        .await?;
    for (product_id, name) in photos {
        let Some(name) = name else { continue };
        links.insert(product_id, files::link(&name).await?);
    }
    Ok(links)
}

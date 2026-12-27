use laravel::model::update;
use laravel::prelude::*;
use laravel::task;
use laravel::time::Timestamp;

use super::files;
use crate::models::Photo;

/// A slow upload that began just before its address ran out can still arrive.
const LATE_MINUTES: i64 = 10;
const AT_ONCE: u64 = 100;

/// Starts `clean_up` without making anyone wait for it. If it fails, the next one catches up.
pub fn clean_up_soon() {
    if let Err(error) = task::background(clean_up()) {
        tracing::warn!(%error, "Photos will be cleaned up later");
    }
}

/// Deletes the files that no bottle uses: replaced, removed, refused, never finished, or left by a deleted bottle or
/// account. Safe to run at any time, also twice at once. The server runs it when it starts and every few minutes.
pub async fn clean_up() -> laravel::Result<()> {
    if !files::enabled() {
        return Ok(());
    }
    let closed: Timestamp = (laravel::now() - LATE_MINUTES.minutes()).into();
    let mut last = 0;
    loop {
        let photos = with_unused_files(closed, last).await?;
        let Some(newest) = photos.last() else {
            return Ok(());
        };
        last = newest.id;
        for photo in photos {
            delete_unused(photo, closed).await?;
        }
    }
}

async fn with_unused_files(closed: Timestamp, after: u64) -> laravel::Result<Vec<Photo>> {
    let off_bottle = Photo::bottle_id.is_null()
        & (Photo::user_id.is_null() | Photo::upload_until.is_null() | Photo::upload_until.lt(closed));
    // On a bottle, only the copy that was checked is used. The uploaded one isn't.
    let late_upload = !Photo::bottle_id.is_null() & Photo::upload_until.lt(closed);
    let photos = Photo::query()
        .filter(off_bottle | late_upload)
        .filter(Photo::id.gt(after))
        .order_by(Photo::id)
        .limit(AT_ONCE)
        .get()
        .await?;
    Ok(photos.into_iter().collect())
}

/// Files first, then the row: it's the only thing that remembers them.
async fn delete_unused(mut photo: Photo, closed: Timestamp) -> laravel::Result<()> {
    if photo.bottle_id.is_some() {
        files::delete_upload(&photo).await?;
        update!(photo { upload_until: None }).await?;
        return Ok(());
    }

    files::delete_all(&photo).await?;
    // While the upload address works, another file can still arrive there. The row waits for that.
    let still_open = photo.upload_until.is_some_and(|until| until >= closed);
    if !still_open {
        photo.delete().await?;
    }
    Ok(())
}

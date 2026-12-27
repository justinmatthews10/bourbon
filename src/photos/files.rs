//! Where the files are: the `s3` disk (Cloudflare R2, or its stand-in on this computer), in a bucket nobody can read.

use std::time::Duration;

use aws_sdk_s3::config::{BehaviorVersion, Credentials, Region};
use aws_sdk_s3::presigning::PresigningConfig;
use aws_sdk_s3::{Client, Config};
use laravel::config::filesystems::{DiskConfig, S3Credentials, S3Disk};
use laravel::prelude::*;
use laravel::storage::{self, Disk, NotFound, TooLarge};
use serde::Serialize;

use crate::models::Photo;

/// The page makes them much smaller than this.
pub const MOST_BYTES: i64 = 2_000_000;
const TYPE: &str = "image/jpeg";

pub const UPLOAD_MINUTES: i64 = 5;
const LINK_MINUTES: i64 = 15;

/// Where the browser sends a file, and what it has to say about it.
#[derive(Serialize)]
pub struct UploadAddress {
    pub url: String,
    #[serde(rename = "type")]
    pub content_type: &'static str,
}

/// The storage settings with their keys, if there are any. Without them the app has no photos and works as usual.
fn settings() -> Option<(S3Disk, S3Credentials)> {
    let config = laravel::config();
    let Some(DiskConfig::S3(disk)) = config.filesystems.disks.get("s3") else {
        return None;
    };
    let keys = disk.credentials.clone()?;
    let missing = disk.bucket.is_empty() || keys.access_key.is_empty() || keys.secret_key.is_empty();
    (!missing).then(|| (disk.clone(), keys))
}

pub fn enabled() -> bool {
    settings().is_some()
}

fn disk() -> laravel::Result<Disk> {
    storage::disk("s3")
}

/// Where the browser puts the file. Only a checked copy ever moves on from there.
fn uploaded(photo: &Photo) -> String {
    format!("photo-uploads/{}.jpg", photo.name)
}

fn checked(name: &str) -> String {
    format!("photos/{name}.jpg")
}

/// An address that takes one JPEG of exactly `size` bytes, for a few minutes.
pub async fn upload_address(photo: &Photo, size: i64) -> laravel::Result<UploadAddress> {
    let (disk, keys) = settings().or_abort(404)?;
    let keys = Credentials::new(keys.access_key, keys.secret_key, keys.session_token, None, "photos");
    let mut config = Config::builder()
        .behavior_version(BehaviorVersion::latest())
        .region(Region::new(disk.region))
        .credentials_provider(keys)
        .force_path_style(disk.path_style);
    if let Some(endpoint) = disk.endpoint {
        config = config.endpoint_url(endpoint);
    }

    // Everything set here is part of the signature: storage refuses another file name, type or size.
    let key = format!("{}/{}", disk.prefix.trim_matches('/'), uploaded(photo));
    let expires = PresigningConfig::expires_in(Duration::from_mins(UPLOAD_MINUTES.unsigned_abs()))?;
    let request = Client::from_conf(config.build())
        .put_object()
        .bucket(disk.bucket)
        .key(key.trim_start_matches('/'))
        .content_type(TYPE)
        .content_length(size)
        .presigned(expires)
        .await?;
    Ok(UploadAddress {
        url: request.uri().to_owned(),
        content_type: TYPE,
    })
}

/// What the browser sent. `None` if there's nothing, or more than allowed.
pub async fn read_upload(photo: &Photo) -> laravel::Result<Option<Vec<u8>>> {
    match disk()?
        .get_with_limit(&uploaded(photo), MOST_BYTES.unsigned_abs())
        .await
    {
        Ok(file) => Ok(Some(file.to_vec())),
        Err(error) if error.is::<NotFound>() || error.is::<TooLarge>() => Ok(None),
        Err(error) => Err(error),
    }
}

pub async fn keep(photo: &Photo, file: Vec<u8>) -> laravel::Result<()> {
    disk()?.put(&checked(&photo.name), file).await
}

pub async fn delete_upload(photo: &Photo) -> laravel::Result<()> {
    disk()?.delete(&uploaded(photo)).await
}

pub async fn delete_all(photo: &Photo) -> laravel::Result<()> {
    delete_upload(photo).await?;
    disk()?.delete(&checked(&photo.name)).await
}

/// An address that shows the photo for a few minutes to anyone who has it, so it only goes on its owner's own pages.
pub async fn link(name: &str) -> laravel::Result<String> {
    disk()?.temporary_url(&checked(name), LINK_MINUTES.minutes()).await
}

/// The one place outside the app that pages may load pictures from and send them to: our bucket, not all of storage.
pub fn allowed_source() -> Option<String> {
    let (disk, _) = settings()?;
    let endpoint = disk
        .endpoint
        .unwrap_or_else(|| format!("https://s3.{}.amazonaws.com", disk.region));
    let endpoint = endpoint.trim_end_matches('/');
    let (scheme, host) = endpoint.split_once("://")?;
    Some(if disk.path_style {
        format!("{endpoint}/{}/", disk.bucket)
    } else {
        format!("{scheme}://{}.{host}/", disk.bucket)
    })
}

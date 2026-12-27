use laravel::config::filesystems::{DiskConfig, Filesystems};
use laravel::config::{self, Env};
use laravel::time::ToSpan;

#[config::section]
fn filesystems(env: &Env) -> Filesystems {
    let mut filesystems = Filesystems::from_env(env);

    // By default a request waits forever. Someone waits for the answer when they save a photo.
    if let Some(DiskConfig::S3(disk)) = filesystems.disks.remove("s3") {
        filesystems.add_disk("s3", disk.connect_timeout(2.seconds()).timeout(8.seconds()));
    }
    filesystems
}

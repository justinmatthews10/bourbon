use laravel::http::Download;
use laravel::prelude::*;

use crate::export::{self, csv};
use crate::models::User;

/// One of the files on the profile page, made from the logged-in person's own data.
pub async fn show(user: Authenticated<User>, Params(file): Params<String>) -> laravel::Result<Download> {
    let make = match file.as_str() {
        "bourbon.json" => |export| Ok(serde_json::to_string_pretty(&export)?),
        "stash.csv" => |export| Ok(csv::stash(&export)),
        "bottles.csv" => |export| Ok(csv::bottles(&export)),
        "ratings.csv" => |export| Ok(csv::ratings(&export)),
        _ => return Err(laravel::abort(404)),
    };
    let make: fn(export::Export) -> laravel::Result<String> = make;

    Ok(Download::new(file, make(export::of(&user).await?)?))
}

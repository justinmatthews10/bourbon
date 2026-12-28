use laravel::inertia;
use laravel::prelude::*;

use super::friends;
use crate::friends::blocks;
use crate::http::Id;
use crate::models::User;

pub async fn destroy(user: Authenticated<User>, Params(Id(id)): Params<Id>) -> laravel::Result<Redirect> {
    let name = blocks::unfriend(&user, id).await?;
    to_friends(format!("{name} is off your friends list."))
}

/// Not back to where the tap was: that can be the page of someone who isn't a friend anymore.
pub fn to_friends(status: impl Into<String>) -> laravel::Result<Redirect> {
    inertia::flash("stays", true)?;
    Ok(redirect!(friends::index).with("status", status.into()))
}

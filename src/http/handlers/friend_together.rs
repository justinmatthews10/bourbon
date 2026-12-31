use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::friends::friend;
use crate::friends::profile::profile;
use crate::http::Id;
use crate::models::User;

pub async fn show(user: Authenticated<User>, Params(Id(id)): Params<Id>) -> laravel::Result<Page> {
    let friend = friend(&user, id).await?;
    Ok(inertia::render(
        "Friends/Together",
        props! { profile => profile(&user, &friend).await? },
    ))
}

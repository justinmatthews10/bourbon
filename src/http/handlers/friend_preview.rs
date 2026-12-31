//! The person's own page, the way their friends see it by the switches of now.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::friends::as_friends_see;
use crate::friends::profile::profile;
use crate::models::User;

pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    let me = as_friends_see(&user);
    Ok(inertia::render(
        "Friends/Preview",
        props! { profile => profile(&user, &me).await? },
    ))
}

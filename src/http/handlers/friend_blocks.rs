use laravel::inertia;
use laravel::prelude::*;

use super::friend_removal::to_friends;
use super::friend_settings;
use crate::friends::blocks;
use crate::http::Id;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct Person {
    /// A friend's id, or that of someone who asked.
    person: i64,
    /// What the page got with that friend or request.
    #[serde(default)]
    shown: Option<String>,
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<Person>) -> laravel::Result<Redirect> {
    let person = u64::try_from(form.person).ok().or_abort(404)?;
    let name = blocks::block(&user, person, form.shown.as_deref()).await?;
    to_friends(format!(
        "{name} is blocked. They can't find you or ask you, and they aren't told."
    ))
}

pub async fn destroy(user: Authenticated<User>, Params(Id(id)): Params<Id>) -> laravel::Result<Redirect> {
    blocks::unblock(&user, id).await?;
    let status = "Unblocked. You aren't friends again until one of you asks.";
    inertia::flash("stays", true)?;
    Ok(redirect!(friend_settings::show).with("status", status))
}

//! Asking someone, and the answer. The buttons are on a share link's page, in search and on the Friends page, so every
//! answer goes back to where the tap was.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use super::friend_settings;
use super::shelf::stay_put;
use crate::friends::requests::{self, Asked, MOST_A_DAY, Outcome};
use crate::http::{Id, wait};
use crate::models::User;

const ALREADY_FRIENDS: &str = "You're friends already, so nothing was changed.";

/// Where a share link goes.
pub async fn create(user: Authenticated<User>, Params(username): Params<String>) -> laravel::Result<Page> {
    Ok(inertia::render(
        "Friends/Add",
        props! {
            person => requests::by_username(&user, &username).await?,
            is_me => user.username.as_ref().is_some_and(|own| own.eq_ignore_ascii_case(&username)),
            settings => friend_settings::of(&user),
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Person {
    #[validate(required.message("Enter a username."))]
    username: String,
}

pub async fn store(user: Authenticated<User>, Valid(person): Valid<Person>) -> laravel::Result<Redirect> {
    stay_put(match requests::ask(&user, &person.username).await? {
        Asked::Requested(username) => format!("You asked {username}. You're friends once they accept."),
        Asked::Friends(name) => format!("You and {name} are friends now."),
        Asked::Nobody => "Nobody here has that username.".to_owned(),
        Asked::NoUsername => "Pick a username first, so they can see who asks.".to_owned(),
        Asked::TooMany(wait) => format!(
            "You asked {MOST_A_DAY} people today, the most there is. You can ask again in {}.",
            wait::in_words(wait)
        ),
    })
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
enum Choice {
    Accept,
    Decline,
}

#[laravel::input]
#[validate(authenticated)]
pub struct Answer {
    answer: Choice,
}

pub async fn update(
    user: Authenticated<User>,
    Params(Id(id)): Params<Id>,
    Valid(form): Valid<Answer>,
) -> laravel::Result<Redirect> {
    let (outcome, done) = match form.answer {
        Choice::Accept => {
            let (outcome, name) = requests::accept(&user, id).await?;
            (outcome, format!("You and {name} are friends now."))
        }
        Choice::Decline => {
            let outcome = requests::decline(&user, id).await?;
            (outcome, "Declined. They aren't told.".to_owned())
        }
    };
    stay_put(describe(&outcome, done))
}

pub async fn destroy(user: Authenticated<User>, Params(Id(id)): Params<Id>) -> laravel::Result<Redirect> {
    let outcome = requests::take_back(&user, id).await?;
    stay_put(describe(
        &outcome,
        "Your request is taken back. You can ask again.".to_owned(),
    ))
}

fn describe(outcome: &Outcome, done: String) -> String {
    match outcome {
        Outcome::Done => done,
        Outcome::AlreadyFriends => ALREADY_FRIENDS.to_owned(),
    }
}

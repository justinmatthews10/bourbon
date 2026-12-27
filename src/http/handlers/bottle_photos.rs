use laravel::prelude::*;
use laravel::validation::invalid;

use super::shelf::stay_put;
use crate::http::Id;
use crate::models::User;
use crate::photos::{self, Attached, Flaw};

#[laravel::input]
#[validate(authenticated)]
pub struct Uploaded {
    upload: u64,
    /// The photo the page showed. Nothing if the bottle had none.
    shown_photo: Option<u64>,
}

/// The last step of adding a photo: the file is in storage by now.
pub async fn update(
    user: Authenticated<User>,
    Params(Id(bottle_id)): Params<Id>,
    Valid(form): Valid<Uploaded>,
) -> laravel::Result<Redirect> {
    match photos::attach(&user, bottle_id, form.upload, form.shown_photo).await? {
        Attached::Done => stay_put("Your photo is saved."),
        Attached::Changed => stay_put(
            "This bottle's photo changed after you opened the page, so yours wasn't saved. This is how it is now.",
        ),
        Attached::NotArrived => invalid!(photo => "The photo didn't arrive in time. Add it again."),
        Attached::Refused(Flaw::NotAPicture) => {
            invalid!(photo => "That file isn't a photo we can show, so it wasn't saved. Try another one.")
        }
        Attached::Refused(Flaw::HiddenData) => {
            invalid!(photo => "That photo still had hidden data in it, like where it was taken, so it wasn't saved.")
        }
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct Shown {
    shown_photo: Option<u64>,
}

pub async fn destroy(
    user: Authenticated<User>,
    Params(Id(bottle_id)): Params<Id>,
    Valid(page): Valid<Shown>,
) -> laravel::Result<Redirect> {
    stay_put(if photos::remove(&user, bottle_id, page.shown_photo).await? {
        "The photo is removed."
    } else {
        "This bottle's photo changed after you opened the page, so nothing was removed. This is how it is now."
    })
}

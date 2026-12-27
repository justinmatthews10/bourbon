use laravel::inertia;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::invalid;

use crate::http::{Id, wait};
use crate::models::User;
use crate::photos;

/// More than anyone photographs in an evening.
const PER_HOUR: u32 = 100;

#[laravel::input]
#[validate(authenticated)]
pub struct File {
    /// The most is `photos::MOST_BYTES`.
    #[validate(between(1, 2_000_000).message("That photo is too big. Try another one."))]
    size: i64,
}

/// The first step of adding a photo: the page gets an address in storage and sends the file there itself.
pub async fn store(
    user: Authenticated<User>,
    Params(Id(bottle_id)): Params<Id>,
    Valid(file): Valid<File>,
) -> laravel::Result<Redirect> {
    if !photos::enabled() {
        return Err(laravel::abort(404));
    }
    if let Err(blocked) = rate_limit::attempt(&format!("photos:{}", user.id), Limit::per_hour(PER_HOUR)).await? {
        let wait = wait::in_words(*blocked.retry_after());
        invalid!(photo => format!("That's a lot of photos at once. Try again in {wait}."));
    }

    let upload = photos::start_upload(&user, bottle_id, file.size).await?;
    inertia::flash("upload", upload)?;
    Ok(Redirect::back())
}

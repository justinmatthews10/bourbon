use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::analytics::{bottle_life, flavors, price_and_rating, proof, spending, styles, summary};
use crate::models::User;

/// "Your stats". It takes no parameters, so there's nothing to ask about anyone else.
pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    Ok(inertia::render(
        "Analytics/Index",
        props! {
            summary => summary::of(&user).await?,
            spending => spending::of(&user).await?,
            price_and_rating => price_and_rating::of(&user).await?,
            flavors => flavors::of(&user).await?,
            bottle_life => bottle_life::of(&user).await?,
            proof => proof::of(&user).await?,
            styles => styles::of(&user).await?,
        },
    ))
}

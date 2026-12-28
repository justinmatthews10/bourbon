use laravel::model::update;
use laravel::prelude::*;

use super::shelf;
use crate::models::{ShelfSort, User};
use crate::stash::listing::Asked;

#[laravel::input]
#[validate(authenticated)]
pub struct Choice {
    #[validate(required.message("Choose an order from the list."), invalid = "Choose an order from the list.")]
    sort: Option<ShelfSort>,
}

impl Choice {
    /// In the profile, so it counts for every stash the person looks at.
    pub(super) async fn remember(&self, user: &User) -> laravel::Result<()> {
        if let Some(sort) = self.sort {
            let mut user = user.clone();
            update!(user { shelf_sort: sort }).await?;
        }
        Ok(())
    }
}

/// Remembers it in the profile, so it's the same on every device. The address carries what the stash page showed: it
/// goes back to that, from the first page.
pub async fn update(
    user: Authenticated<User>,
    Query(asked): Query<Asked>,
    session: Session,
    Valid(choice): Valid<Choice>,
) -> laravel::Result<Redirect> {
    choice.remember(&user).await?;
    // Chosen while a bottle was being opened: this got here instead of the page that would have said so, with its Undo.
    session.reflash();
    Ok(redirect!(shelf::index).with_query(asked.tidied()))
}

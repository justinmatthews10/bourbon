//! What a change between two people has to lock first, until its transaction ends (stories 8.2 and 8.3).
//!
//! Their two rows stand in for whatever is between them: before the first request there is no row of that to lock.

use laravel::prelude::*;

use crate::models::{Friendship, User};

/// Locks both people, always the lower id first, so two changes can't wait for each other forever. Returns the person
/// who makes the change as they are now. Call this inside a transaction.
pub(super) async fn both(person: &User, other_id: u64) -> laravel::Result<User> {
    let (low, high) = Friendship::pair(person.id, other_id);
    let low = User::query().lock_for_update().find(low).await?;
    let high = User::query().lock_for_update().find(high).await?;
    let mut both = low.into_iter().chain(high);
    both.find(|locked| locked.id == person.id).or_abort(404)
}

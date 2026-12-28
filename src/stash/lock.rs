//! What a change to someone's shelf has to lock first, until its transaction ends. Always the person, then the bourbon,
//! so two changes can't wait for each other forever. Call these inside a transaction.
//!
//! The person's row stands in for their whole shelf: a bourbon that isn't on it yet has no row of its own to lock.

use crate::models::{Bottle, Product, ProductStatus, Tasting, User};

/// A bourbon the person is about to add, rate or put on their wishlist. `None` if it was merged into another one.
/// A 404 if they can't see it.
pub async fn bourbon(user: &User, product_id: u64) -> laravel::Result<Option<Product>> {
    person(user).await?;
    let product = unmoving(product_id).await?;
    if product.status == ProductStatus::Merged {
        return Ok(None);
    }

    let visible = Product::query().filter(Product::visible_to(user));
    visible.find_or_fail(product_id).await.map(Some)
}

/// The person's own bottle, or a 404.
pub(crate) async fn bottle(user: &User, bottle_id: u64) -> laravel::Result<Bottle> {
    person(user).await?;
    loop {
        let bottle = user.bottles().find_or_fail(bottle_id).await?;
        unmoving(bottle.product_id).await?;

        // A merge that finished just now moved it to another bourbon, which has to be locked instead.
        let still_there = user.bottles().filter(Bottle::product_id.eq(bottle.product_id));
        if let Some(bottle) = still_there.find(bottle_id).await? {
            return Ok(bottle);
        }
    }
}

/// The person's own tasting, or a 404.
pub(super) async fn tasting(user: &User, tasting_id: u64) -> laravel::Result<Tasting> {
    person(user).await?;
    loop {
        let tasting = user.tastings().find_or_fail(tasting_id).await?;
        unmoving(tasting.product_id).await?;

        // As for a bottle: a merge that finished just now moved it.
        let still_there = user.tastings().filter(Tasting::product_id.eq(tasting.product_id));
        if let Some(tasting) = still_there.with(Tasting::flavor_tags).find(tasting_id).await? {
            return Ok(tasting);
        }
    }
}

pub(crate) async fn person(user: &User) -> laravel::Result<()> {
    User::query().lock_for_update().find_or_fail(user.id).await?;
    Ok(())
}

/// Waits for a merge or an edit of the bourbon to finish, and holds off the next one. People don't wait for each other.
async fn unmoving(product_id: u64) -> laravel::Result<Product> {
    Product::query().shared_lock().find_or_fail(product_id).await
}

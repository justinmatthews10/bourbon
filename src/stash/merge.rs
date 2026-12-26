//! What a catalog merge (`catalog::merge`) does to everyone's shelves.

use laravel::db;
use laravel::model::update;

use crate::models::{Product, ShelfEntry};
use crate::stash::shelf;

/// How many people have this bourbon on their shelf.
pub async fn people_with(product: &Product) -> laravel::Result<u64> {
    ShelfEntry::query()
        .filter(ShelfEntry::product_id.eq(product.id))
        .count()
        .await
}

/// Moves everyone's entry, bottles and tastings of `from` to `kept`. Call it inside the merge's transaction with both
/// bourbons locked, after the releases that carry over have moved and before the others are deleted.
pub async fn move_to_kept(from: &Product, kept: &Product) -> laravel::Result<()> {
    move_entries(from.id, kept.id).await?;
    move_bottles_and_tastings(from.id, kept.id).await?;
    shelf::follow_bottles(ShelfEntry::query().filter(ShelfEntry::product_id.eq(kept.id))).await
}

/// Someone who has both keeps one entry, with the stronger state.
async fn move_entries(from_id: u64, kept_id: u64) -> laravel::Result<()> {
    db::query!(
        "with strength(state, place) as (values ('wishlist', 1), ('tasted', 2), ('owned', 3))
        update shelf_entries as kept set state = gone.state, updated_at = now()
        from shelf_entries as gone, strength as gone_strength, strength as kept_strength
        where kept.product_id = {kept_id} and gone.product_id = {from_id} and gone.user_id = kept.user_id
            and gone_strength.state = gone.state and kept_strength.state = kept.state
            and gone_strength.place > kept_strength.place"
    )
    .update()
    .await?;
    db::query!(
        "delete from shelf_entries as gone using shelf_entries as kept
        where gone.product_id = {from_id} and kept.product_id = {kept_id} and kept.user_id = gone.user_id"
    )
    .delete()
    .await?;
    update!(ShelfEntry::query().filter(ShelfEntry::product_id.eq(from_id)) { product_id: kept_id }).await?;
    Ok(())
}

/// Those on a release that moved are there already: the database moved them along. A release that's still on `from` is
/// one `kept` has too, so its bottles and tastings go to the one with the same label.
async fn move_bottles_and_tastings(from_id: u64, kept_id: u64) -> laravel::Result<()> {
    db::query!(
        "update bottles set product_id = {kept_id}, updated_at = now(), release_id = (
            select same.id from releases as gone join releases as same
                on same.product_id = {kept_id} and same.kind = gone.kind and lower(same.label) = lower(gone.label)
            where gone.id = bottles.release_id
        )
        where product_id = {from_id}"
    )
    .update()
    .await?;
    db::query!(
        "update tastings set product_id = {kept_id}, updated_at = now(), release_id = (
            select same.id from releases as gone join releases as same
                on same.product_id = {kept_id} and same.kind = gone.kind and lower(same.label) = lower(gone.label)
            where gone.id = tastings.release_id
        )
        where product_id = {from_id}"
    )
    .update()
    .await?;
    Ok(())
}

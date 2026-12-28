//! What a catalog merge (`catalog::merge`) does to everyone's shelves.

use laravel::db;
use laravel::model::update;

use crate::models::{Bottle, Product, ShelfEntry};
use crate::stash::{shelf, stoppers};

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
    if !stoppers::has_letter(kept) {
        let lettered = Bottle::product_id.eq(kept.id) & !Bottle::stopper_letter.is_null();
        update!(Bottle::query().filter(lettered) { stopper_letter: None }).await?;
    }
    shelf::follow_bottles(ShelfEntry::query().filter(ShelfEntry::product_id.eq(kept.id))).await
}

/// Someone who has both keeps one entry, with the stronger state. How it was before the bottles is the stronger of the
/// two as well, and an entry without bottles counts as it is now.
async fn move_entries(from_id: u64, kept_id: u64) -> laravel::Result<()> {
    db::query!(
        "with both_entries as (
            select user_id, product_id, state,
                state = 'owned' or state_before_bottles is not null as from_bottles,
                coalesce(state_before_bottles, case state when 'owned' then 'off_shelf' else state end) as before
            from shelf_entries where product_id in ({from_id}, {kept_id})
        ), strongest as (
            select user_id,
                (array_agg(state order by array_position(array['owned', 'tasted', 'wishlist'], state::text)))[1] as state,
                case when bool_or(from_bottles) then (array_agg(
                    before order by array_position(array['tasted', 'wishlist', 'off_shelf'], before::text)
                ))[1] end as before
            from both_entries group by user_id having count(*) = 2
        )
        update shelf_entries as kept
        set state = strongest.state, state_before_bottles = strongest.before, updated_at = now()
        from strongest
        where kept.product_id = {kept_id} and kept.user_id = strongest.user_id
            and (kept.state, kept.state_before_bottles) is distinct from (strongest.state, strongest.before)"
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

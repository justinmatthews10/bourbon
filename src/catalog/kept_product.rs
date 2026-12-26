use laravel::db;

/// Follows merges to the bourbon that was kept, or `None` if this one was never merged. A kept bourbon can be merged
/// again later. `union` drops repeats, so merges that point at each other end the search.
pub async fn kept_id(merged_id: i64) -> laravel::Result<Option<i64>> {
    db::query!(
        "with recursive trail(id, next_id) as (
            select id, merged_into_id from products where id = {merged_id} and status = 'merged'
            union
            select products.id, products.merged_into_id from products join trail on products.id = trail.next_id
        )
        select id from trail where next_id is null"
    )
    .scalar::<i64>()
    .await
}

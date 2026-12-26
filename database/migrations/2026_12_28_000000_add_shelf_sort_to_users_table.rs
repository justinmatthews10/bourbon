use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table
                .enumeration(
                    "shelf_sort",
                    ["recently_added", "name", "my_rating", "rarity", "proof", "open_first"],
                )
                .default("recently_added");
        })
        .await
}

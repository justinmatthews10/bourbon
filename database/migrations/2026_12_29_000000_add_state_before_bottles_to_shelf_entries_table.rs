use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("shelf_entries", |table| {
            table
                .enumeration("state_before_bottles", ["off_shelf", "tasted", "wishlist"])
                .nullable()
                .comment("What the bourbon goes back to when bottles added by mistake are removed");
        })
        .await
}

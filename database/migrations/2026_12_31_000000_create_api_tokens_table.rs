use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("api_tokens", |table| {
            table.id();
            table.foreign_id("user_id").index().constrained().cascade_on_delete();
            table
                .string("token_hash")
                .unique()
                .comment("SHA-256. The token itself is shown once and never kept");
            table
                .string("password_mark")
                .comment("SHA-256 of the password hash it was made with. A new password ends it");
            table.timestamp("expires_at");
            table.timestamps();
        })
        .await
}

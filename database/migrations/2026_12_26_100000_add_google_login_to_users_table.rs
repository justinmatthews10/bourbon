use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            // Empty for people who only log in with Google.
            table.string("password").nullable().change();
            table.string("google_id").nullable().unique();
        })
        .await
}

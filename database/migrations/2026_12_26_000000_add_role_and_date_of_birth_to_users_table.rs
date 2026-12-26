use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("role").default("user");
            // Empty for accounts made before this column, and for new Google accounts until they give it.
            table.date("date_of_birth").nullable();
        })
        .await
}

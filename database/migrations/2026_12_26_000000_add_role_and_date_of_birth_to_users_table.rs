use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("role").default("user");
            // Empty for accounts made before this column.
            table.date("date_of_birth").nullable();
        })
        .await
}

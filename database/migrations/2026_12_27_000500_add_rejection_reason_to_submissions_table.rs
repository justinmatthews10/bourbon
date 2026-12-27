use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("submissions", |table| {
            table
                .text("rejection_reason")
                .nullable()
                .comment("Shown to the person who sent it. Optional");
        })
        .await
}

use laravel::db::Transaction;

/// Empty for requests from before this. The username someone has by now could be one they picked after they said no.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("friendships", |table| {
            table
                .string("asked_username")
                .nullable()
                .comment("What the person who was asked was called then");
        })
        .await
}

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("bottles", |table| {
            table
                .enumeration("stopper_letter", ["B", "L", "A", "N", "T", "O", "N:", "S"])
                .nullable()
                .comment("Only for Blanton's. The second N of the name has a colon on the stopper too");
        })
        .await
}

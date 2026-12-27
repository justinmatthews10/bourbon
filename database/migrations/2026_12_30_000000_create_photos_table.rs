use laravel::db::Transaction;

/// A row outlives its bottle and its person, because the file in storage still has to be deleted. `photos::clean_up`
/// deletes the file first, then the row.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("photos", |table| {
            table.id();
            table
                .foreign_id("user_id")
                .nullable()
                .comment("Empty means nobody's any more: delete the file")
                .index()
                .constrained()
                .null_on_delete();
            table
                .foreign_id("bottle_id")
                .nullable()
                .comment("Empty until the uploaded file is checked")
                .unique()
                .constrained()
                .null_on_delete();
            table.string("name").unique().comment("Random. The files are named after it");
            table
                .timestamp("upload_until")
                .nullable()
                .comment("The upload address works until then. Empty once its file is gone for good");
            table.timestamps();

            table.index(["upload_until"]);
        })
        .await
}

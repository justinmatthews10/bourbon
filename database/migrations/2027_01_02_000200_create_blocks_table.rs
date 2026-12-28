use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("blocks", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table
                .foreign_id("blocked_id")
                .index()
                .references("users")
                .cascade_on_delete();
            table.string("username").nullable();
            table.timestamps();

            table.unique(["user_id", "blocked_id"]);
            table.check("blocks_two_people_check", col("user_id").ne(col("blocked_id")));
        })
        .await
}

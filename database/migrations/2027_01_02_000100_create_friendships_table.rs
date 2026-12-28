use laravel::db::{Transaction, col};

/// One row for two people, from the first request on, whoever asks. The lower id always comes first, so there can't be
/// a second row the other way around.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("friendships", |table| {
            table.id();
            table
                .foreign_id("low_user_id")
                .references("users")
                .cascade_on_delete();
            table
                .foreign_id("high_user_id")
                .index()
                .references("users")
                .cascade_on_delete();
            table.big_integer("asked_by").comment("One of the two");
            table
                .enumeration("state", ["waiting", "accepted", "declined"])
                .default("waiting");
            table
                .boolean("taken_back")
                .default(false)
                .comment("Declined, and then taken back by the person who asked");
            table.timestamps();

            table.unique(["low_user_id", "high_user_id"]);
            table.check("friendships_order_check", col("low_user_id").lt(col("high_user_id")));
            table.check(
                "friendships_asked_by_check",
                col("asked_by").eq(col("low_user_id")) | col("asked_by").eq(col("high_user_id")),
            );
            table.check(
                "friendships_taken_back_check",
                col("taken_back").eq(false) | col("state").eq("declined"),
            );
        })
        .await
}

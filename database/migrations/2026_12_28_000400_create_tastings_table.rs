use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tastings", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("product_id").index().constrained().restrict_on_delete();
            table.foreign_id("release_id").nullable();
            table.date("tasted_on");
            table.decimal("stars", 2, 1);
            table.text("nose").nullable();
            table.text("palate").nullable();
            table.text("finish").nullable();
            table.timestamps();

            table.index(["user_id", "product_id", "tasted_on"]);
            table.index(["release_id", "product_id"]);
            // A release that moves to another bourbon takes its tastings along.
            table
                .foreign(["release_id", "product_id"])
                .references("releases", ["id", "product_id"])
                .cascade_on_update()
                .restrict_on_delete();

            table.check(
                "tastings_stars_check",
                db::raw!("stars between 0.5 and 5 and stars * 2 = trunc(stars * 2)"),
            );
        })
        .await?;

    tx.schema()
        .create("tasting_flavor_tags", |table| {
            table.foreign_id("tasting_id").constrained().cascade_on_delete();
            table.foreign_id("flavor_tag_id").index().constrained().restrict_on_delete();

            table.primary(["tasting_id", "flavor_tag_id"]);
        })
        .await
}

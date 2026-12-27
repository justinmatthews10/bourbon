use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Lets a bottle or tasting point at a release and its bourbon together, so the two always match.
    tx.schema()
        .alter("releases", |table| {
            table.unique(["id", "product_id"]);
        })
        .await?;

    tx.schema()
        .create("bottles", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("product_id").index().constrained().restrict_on_delete();
            table.foreign_id("release_id").nullable();
            table
                .decimal("price", 8, 2)
                .nullable()
                .comment("Empty means not known, which isn't the same as free");
            table.string("store").nullable();
            table.date("purchase_date").nullable();
            table.small_integer("size_ml").default(750);
            table
                .enumeration("status", ["sealed", "open", "finished"])
                .default("sealed");
            table.date("opened_on").nullable();
            table.date("finished_on").nullable();
            table.timestamps();

            table.index(["user_id", "product_id"]);
            table.index(["release_id", "product_id"]);
            // A release that moves to another bourbon takes its bottles along.
            table
                .foreign(["release_id", "product_id"])
                .references("releases", ["id", "product_id"])
                .cascade_on_update()
                .restrict_on_delete();

            table.check("bottles_price_check", db::raw!("price >= 0"));
            table.check("bottles_store_check", db::raw!("btrim(store) <> ''"));
            table.check("bottles_size_ml_check", db::raw!("size_ml in (375, 700, 750, 1000, 1750)"));
            table.check(
                "bottles_status_dates_check",
                db::raw!(
                    "case status
                        when 'sealed' then opened_on is null and finished_on is null
                        when 'open' then opened_on is not null and finished_on is null
                        else finished_on is not null
                    end"
                ),
            );
            table.check(
                "bottles_date_order_check",
                db::raw!(
                    "(opened_on is null or purchase_date is null or opened_on >= purchase_date)
                    and (finished_on is null or opened_on is null or finished_on >= opened_on)
                    and (finished_on is null or purchase_date is null or finished_on >= purchase_date)"
                ),
            );
        })
        .await
}

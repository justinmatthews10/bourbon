use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("products", |table| {
            table
                .decimal("store_price", 8, 2)
                .nullable()
                .comment("An estimate for a 750 ml bottle. Empty means not known");
            table.date("store_price_on").nullable().comment("The day the price is from");
            table
                .timestamp("store_price_edited_at")
                .nullable()
                .comment("When an admin last changed the price. catalog:prices then leaves it alone");
            table.check("products_store_price_check", db::raw!("store_price > 0"));
        })
        .await?;

    tx.schema()
        .alter("bottles", |table| {
            table
                .decimal("own_value", 8, 2)
                .nullable()
                .comment("What its owner says it counts for, in place of the store price. Only for its owner");
            table.check("bottles_own_value_check", db::raw!("own_value >= 0"));
        })
        .await
}

use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("releases", |table| {
            table.id();
            table.foreign_id("product_id").constrained().cascade_on_delete();
            table.enumeration("kind", ["batch", "year", "pick"]);
            table.string("label");
            table
                .decimal("proof", 5, 2)
                .nullable()
                .comment("Empty means the product's proof");
            table
                .enumeration("availability", ["everyday", "wide", "limited", "allocated", "discontinued"])
                .nullable()
                .comment("Empty means the product's availability");
            table.timestamps();

            table.check("releases_label_check", db::raw!("btrim(label) <> ''"));
            table.check("releases_proof_check", db::raw!("proof > 0 and proof <= 200"));
        })
        .await?;

    tx.query("create unique index releases_label_unique on releases (product_id, kind, lower(label))")
        .statement()
        .await?;
    Ok(())
}

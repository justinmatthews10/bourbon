use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("product_aliases", |table| {
            table.id();
            table.foreign_id("product_id").constrained().cascade_on_delete();
            table.string("name");
            table.text("name_key").stored_as(db::raw!("search_key(name)"));
            table.timestamps();

            table.unique(["product_id", "name_key"]);
            table.check("product_aliases_name_check", db::raw!("name_key <> ''"));
        })
        .await
}

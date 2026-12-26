use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("images", |table| {
            table.id();
            table.foreign_id("product_id").unique().constrained().cascade_on_delete();
            table.enumeration("kind", ["licensed_photo", "generic_illustration"]);
            table.string("path").comment("Where the file is in public storage");
            table
                .text("source_url")
                .nullable()
                .comment("Only our own illustrations have none");
            table.string("license");
            table.text("credit");
            table.timestamps();

            table.check("images_path_check", db::raw!("btrim(path) <> ''"));
            table.check("images_license_check", db::raw!("btrim(license) <> ''"));
            table.check("images_credit_check", db::raw!("btrim(credit) <> ''"));
            // The bourbon page links to it, so nothing but a web address is allowed.
            table.check("images_source_url_check", db::raw!("source_url ~ '^https?://[^[:space:]]+$'"));
            table.check(
                "images_licensed_photo_check",
                db::raw!("kind = 'generic_illustration' or source_url is not null"),
            );
        })
        .await
}

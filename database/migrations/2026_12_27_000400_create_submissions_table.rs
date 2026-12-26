use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("submissions", |table| {
            table.id();
            // The review status is the product's own status, so the two can never disagree.
            table.foreign_id("product_id").unique().constrained().cascade_on_delete();
            // Deleting an account removes the person and keeps the bourbon.
            table
                .foreign_id("submitter_id")
                .nullable()
                .index()
                .references("users")
                .null_on_delete();
            table
                .string("draft_file")
                .nullable()
                .unique()
                .comment("The file a Claude draft came from");
            table.jsonb("proposed").comment("What was sent in, before any edits");
            table.jsonb("sources").default("[]");
            table.timestamps();

            table.check(
                "submissions_origin_check",
                db::raw!("submitter_id is null or draft_file is null"),
            );
            table.check("submissions_proposed_check", db::raw!("jsonb_typeof(proposed) = 'object'"));
            table.check("submissions_sources_check", db::raw!("jsonb_typeof(sources) = 'array'"));
            table.check(
                "submissions_draft_sources_check",
                db::raw!("draft_file is null or sources <> '[]'"),
            );
        })
        .await
}

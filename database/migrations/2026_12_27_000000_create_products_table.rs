use laravel::db::{self, Transaction};

/// Letters and digits only, in lower case, with apostrophes and dots dropped, so "W.L. Weller", "WL Weller" and
/// a phone's curly apostrophe all find the same bourbon. A dot before a digit stays a gap: "1.5" isn't "15".
const SEARCH_KEY: &str = r"
    create function search_key(value text) returns text language sql immutable strict parallel safe
    return btrim(regexp_replace(
        regexp_replace(translate(lower(value), '''’‘`', ''), '\.([^0-9]|$)', '\1', 'g'),
        '[^[:alnum:]]+', ' ', 'g'
    ))
";

/// Counts each known style once, so an unknown or repeated one makes the two sides differ.
const STYLES_KNOWN_AND_DISTINCT: &str = r#"
    alter table products add constraint products_styles_check check (
        jsonb_array_length(styles) =
            (styles @> '"bourbon"')::int
            + (styles @> '"straight_bourbon"')::int
            + (styles @> '"bottled_in_bond"')::int
            + (styles @> '"wheated"')::int
            + (styles @> '"high_rye"')::int
            + (styles @> '"small_batch"')::int
            + (styles @> '"single_barrel"')::int
            + (styles @> '"cask_strength"')::int
    )
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SEARCH_KEY).statement().await?;

    tx.schema()
        .create("products", |table| {
            table.id();
            table.string("name");
            table.string("brand");
            table.string("distillery_name");
            table.jsonb("styles").default("[]");
            table.decimal("proof", 5, 2);
            table.small_integer("age_years").nullable().comment("Empty means no age statement");
            table.small_integer("corn_percent").nullable().comment("All four empty means undisclosed");
            table.small_integer("rye_percent").nullable();
            table.small_integer("wheat_percent").nullable();
            table.small_integer("barley_percent").nullable();
            table.enumeration("price_range", ["$", "$$", "$$$", "$$$$"]).nullable();
            table
                .enumeration("availability", ["everyday", "wide", "limited", "allocated", "discontinued"])
                .nullable();
            table.text("description").nullable();
            table
                .enumeration("status", ["draft", "approved", "rejected", "merged"])
                .default("draft");
            table
                .foreign_id("merged_into_id")
                .nullable()
                .references("products")
                .restrict_on_delete();
            table.text("name_key").stored_as(db::raw!("search_key(name)"));
            table.text("brand_key").stored_as(db::raw!("search_key(brand)"));
            table
                .text("search_text")
                .stored_as(db::raw!("search_key(name || ' ' || brand || ' ' || distillery_name)"));
            table.timestamps();

            table.check("products_name_check", db::raw!("name_key <> ''"));
            table.check("products_brand_check", db::raw!("brand_key <> ''"));
            table.check("products_distillery_name_check", db::raw!("search_key(distillery_name) <> ''"));
            table.check("products_proof_check", db::raw!("proof > 0 and proof <= 200"));
            table.check("products_age_years_check", db::raw!("age_years between 1 and 50"));
            table.check(
                "products_mashbill_check",
                db::raw!(
                    "num_nonnulls(corn_percent, rye_percent, wheat_percent, barley_percent) = 0
                    or (num_nonnulls(corn_percent, rye_percent, wheat_percent, barley_percent) = 4
                        and least(corn_percent, rye_percent, wheat_percent, barley_percent) >= 0
                        and corn_percent + rye_percent + wheat_percent + barley_percent <= 100)"
                ),
            );
            table.check(
                "products_merged_check",
                db::raw!("(status = 'merged') = (merged_into_id is not null) and merged_into_id is distinct from id"),
            );
            table.check(
                "products_approved_check",
                db::raw!("status <> 'approved' or (availability is not null and jsonb_array_length(styles) > 0)"),
            );
        })
        .await?;

    tx.query(STYLES_KNOWN_AND_DISTINCT).statement().await?;

    // Drafts may repeat a name: two people can suggest the same bourbon before either is approved.
    tx.query(
        "create unique index products_approved_name_unique on products (brand_key, name_key) where status = 'approved'",
    )
    .statement()
    .await?;
    Ok(())
}

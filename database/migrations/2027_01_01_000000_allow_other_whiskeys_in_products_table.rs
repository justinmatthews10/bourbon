use laravel::db::Transaction;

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
            + (styles @> '"rye_whiskey"')::int
            + (styles @> '"straight_rye"')::int
            + (styles @> '"tennessee"')::int
            + (styles @> '"wheat_whiskey"')::int
            + (styles @> '"american_single_malt"')::int
            + (styles @> '"american_whiskey"')::int
            + (styles @> '"scotch_single_malt"')::int
            + (styles @> '"scotch_blended"')::int
            + (styles @> '"irish"')::int
            + (styles @> '"canadian"')::int
            + (styles @> '"japanese"')::int
            + (styles @> '"world_whisky"')::int
    )
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("alter table products drop constraint products_styles_check")
        .statement()
        .await?;
    tx.query(STYLES_KNOWN_AND_DISTINCT).statement().await?;
    Ok(())
}

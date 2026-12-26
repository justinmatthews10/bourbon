use laravel::db::{self, Transaction};

/// Read when the app is built. This runs once per database, so a later change to the list needs its own migration.
const TAGS: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/data/seed/flavor-tags.csv"));

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("flavor_tags", |table| {
            table.id();
            table.string("name").unique();
            table.enumeration("family", ["sweet", "fruit", "spice", "wood", "grain", "other"]);
        })
        .await?;

    for line in TAGS.lines().skip(1) {
        let (name, family) = line
            .split_once(',')
            .ok_or_else(|| laravel::Error::msg(format!("flavor-tags.csv: no family in \"{line}\"")))?;
        db::query!(tx, "insert into flavor_tags (name, family) values ({name}, {family})")
            .insert()
            .await?;
    }
    Ok(())
}

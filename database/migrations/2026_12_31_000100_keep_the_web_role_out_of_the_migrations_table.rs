use laravel::db::Transaction;

/// `docker/database/roles.sql` does the same. But when it runs on a database without any tables, the table that records
/// migrations comes later, and the `web` role gets the rights it has on every new table.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "do $$ begin
            if exists (select from pg_roles where rolname = 'web') then
                revoke insert, update, delete on migrations from web;
            end if;
        end $$",
    )
    .statement()
    .await?;
    Ok(())
}

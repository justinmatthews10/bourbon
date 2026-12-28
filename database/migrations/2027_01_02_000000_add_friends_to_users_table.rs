use laravel::db::Transaction;

/// "SamR" and "samr" are the same person, so the database compares usernames in lower case.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table
                .string("username")
                .nullable()
                .comment("Empty means nobody can find or ask this person");
            table
                .boolean("shares_stash")
                .default(true)
                .comment("Friends see the stash, stars and flavors");
            table.boolean("shares_wishlist").default(true);
            table
                .boolean("shares_notes")
                .default(false)
                .comment("Off until chosen: notes were written when nobody else could read them");
            table
                .timestamp("friends_seen_at")
                .nullable()
                .comment("When the Friends page was last opened");
        })
        .await?;
    tx.query("alter table users add constraint users_username_check check (username ~ '^[A-Za-z0-9_]{3,20}$')")
        .statement()
        .await?;
    tx.query("create unique index users_username_unique on users (lower(username))")
        .statement()
        .await?;
    Ok(())
}

//! What's on the shelf and not rated yet (story 7.9).

use laravel::db;
use serde::Serialize;

use crate::models::User;

#[derive(Debug, Serialize)]
pub struct NotTried {
    /// At most 10. Those with an open bottle first, then by name.
    pub whiskeys: Vec<Whiskey>,
    /// Also those that didn't fit.
    pub total: i64,
    /// Whiskeys with a sealed or open bottle, rated or not.
    pub on_shelf: i64,
}

#[derive(Debug, Serialize, db::FromRow)]
pub struct Whiskey {
    pub id: u64,
    pub is_open: bool,
}

#[derive(db::FromRow)]
struct Counts {
    total: i64,
    on_shelf: i64,
}

pub async fn of(user: &User) -> laravel::Result<NotTried> {
    let Counts { total, on_shelf } = counts(user).await?;
    Ok(NotTried {
        whiskeys: first_10(user).await?,
        total,
        on_shelf,
    })
}

async fn counts(user: &User) -> laravel::Result<Counts> {
    let user_id = user.id;
    let counts = db::query!(
        "select count(distinct product_id) as on_shelf,
            count(distinct product_id) filter (
                where not exists (
                    select 1 from tastings where user_id = {user_id} and product_id = bottles.product_id
                )
            ) as total
        from bottles where user_id = {user_id} and status <> 'finished'"
    )
    .select_one_as::<Counts>()
    .await?;
    Ok(counts.unwrap_or(Counts { total: 0, on_shelf: 0 }))
}

async fn first_10(user: &User) -> laravel::Result<Vec<Whiskey>> {
    let user_id = user.id;
    db::query!(
        "select products.id, bool_or(bottles.status = 'open') as is_open
        from bottles join products on products.id = bottles.product_id
        where bottles.user_id = {user_id} and bottles.status <> 'finished' and not exists (
            select 1 from tastings where user_id = {user_id} and product_id = products.id
        )
        group by products.id
        order by is_open desc, name_key, products.id
        limit 10"
    )
    .select_as::<Whiskey>()
    .await
}

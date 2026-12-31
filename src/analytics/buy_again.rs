//! What someone loves and is running low on (story 7.8).

use laravel::db;
use laravel::numeric::Decimal;
use serde::Serialize;

use crate::models::User;

#[derive(Debug, Serialize)]
pub struct BuyAgain {
    /// At most 10. The most stars first, then the fewest bottles, then by name.
    pub whiskeys: Vec<Whiskey>,
    /// Also those that didn't fit.
    pub total: i64,
}

#[derive(Debug, Serialize)]
pub struct Whiskey {
    pub id: u64,
    /// The average of their ratings, to one decimal.
    pub stars: Decimal,
    /// Sealed or open bottles: 0 or 1.
    pub on_shelf: i64,
    /// Whether they ever had a bottle, finished ones included.
    pub had_bottle: bool,
    /// For their newest bottle with a price. `None` without one.
    pub last_paid: Option<Decimal>,
}

#[derive(db::FromRow)]
struct Row {
    id: u64,
    stars: Decimal,
    on_shelf: i64,
    had_bottle: bool,
    last_paid: Option<Decimal>,
    total: i64,
}

pub async fn of(user: &User) -> laravel::Result<BuyAgain> {
    let user_id = user.id;
    let rows = db::query!(
        "with loved as (
            select product_id, avg(stars) as stars
            from tastings where user_id = {user_id}
            group by product_id having avg(stars) >= 4
        ), had as (
            select product_id, count(*) filter (where status <> 'finished') as on_shelf,
                (array_agg(price order by purchase_date desc nulls last, id desc)
                    filter (where price is not null))[1] as last_paid
            from bottles where user_id = {user_id}
            group by product_id
        )
        select products.id, round(stars, 1) as stars, coalesce(on_shelf, 0) as on_shelf,
            had.product_id is not null as had_bottle, last_paid, count(*) over () as total
        from loved
        join products on products.id = loved.product_id
        left join had on had.product_id = loved.product_id
        where coalesce(on_shelf, 0) <= 1
        -- 10 decimals: the database writes the same average with more or fewer digits, which then isn't a tie.
        order by round(loved.stars, 10) desc, coalesce(on_shelf, 0), name_key, products.id
        limit 10"
    )
    .select_as::<Row>()
    .await?;

    Ok(BuyAgain {
        total: rows.first().map_or(0, |row| row.total),
        whiskeys: rows.into_iter().map(Whiskey::from).collect(),
    })
}

impl From<Row> for Whiskey {
    fn from(row: Row) -> Self {
        Self {
            id: row.id,
            stars: row.stars,
            on_shelf: row.on_shelf,
            had_bottle: row.had_bottle,
            last_paid: row.last_paid,
        }
    }
}

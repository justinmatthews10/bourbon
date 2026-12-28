//! Whether someone likes the expensive ones more (story 7.3).

use laravel::db;
use laravel::numeric::Decimal;
use serde::Serialize;

use crate::models::User;

#[derive(Debug, Serialize)]
pub struct PriceAndRating {
    pub chart: Option<Chart>,
    /// Whiskeys with a rating but no price.
    pub not_counted: i64,
}

#[derive(Debug, Serialize)]
pub struct Chart {
    /// By price, then by name.
    pub whiskeys: Vec<Whiskey>,
    /// Where in `whiskeys` the best buy is.
    pub best_buy: usize,
}

#[derive(Debug, Serialize)]
pub struct Whiskey {
    pub id: u64,
    pub name: String,
    /// The average of what they paid, in cents.
    pub price: Decimal,
    /// The average of their ratings, to one decimal.
    pub stars: Decimal,
}

/// With fewer whiskeys that have both a price and a rating, there's no chart.
const ENOUGH: usize = 5;

#[derive(db::FromRow)]
struct Row {
    id: u64,
    name: String,
    price: Decimal,
    stars: Decimal,
    is_best_buy: bool,
}

pub async fn of(user: &User) -> laravel::Result<PriceAndRating> {
    let rows = priced_and_rated(user).await?;
    let best_buy = rows.iter().position(|row| row.is_best_buy);
    let chart = best_buy.filter(|_| rows.len() >= ENOUGH).map(|best_buy| Chart {
        whiskeys: rows.into_iter().map(Whiskey::from).collect(),
        best_buy,
    });
    Ok(PriceAndRating {
        chart,
        not_counted: rated_without_price(user).await?,
    })
}

impl From<Row> for Whiskey {
    fn from(row: Row) -> Self {
        Self {
            id: row.id,
            name: row.name,
            price: row.price,
            stars: row.stars,
        }
    }
}

/// The best buy has the most stars of those that cost the median or less, then the lowest price, then the first name.
async fn priced_and_rated(user: &User) -> laravel::Result<Vec<Row>> {
    let user_id = user.id;
    db::query!(
        "with paid as (
            -- The database writes the same average with more or fewer digits, depending on how many numbers it's of.
            -- Without the 10 decimals, 3.5 / 3 and 7 / 6 wouldn't be equal.
            select product_id, round(avg(price), 10) as price
            from bottles where user_id = {user_id} and price is not null
            group by product_id
        ), rated as (
            select product_id, round(avg(stars), 10) as stars
            from tastings where user_id = {user_id}
            group by product_id
        ), whiskeys as (
            select products.id, products.name, products.name_key, paid.price, rated.stars,
                row_number() over (order by paid.price) as place, count(*) over () as number
            from paid
            join rated using (product_id)
            join products on products.id = product_id
        ), median as (
            -- The middle one, or the average of the middle two. percentile_cont isn't exact.
            select avg(price) as price from whiskeys where place in ((number + 1) / 2, number / 2 + 1)
        )
        select id, name, round(whiskeys.price, 2) as price, round(stars, 1) as stars,
            row_number() over (
                order by whiskeys.price <= median.price desc, stars desc, whiskeys.price, name_key, id
            ) = 1 as is_best_buy
        from whiskeys cross join median
        order by whiskeys.price, name_key, id"
    )
    .select_as::<Row>()
    .await
}

async fn rated_without_price(user: &User) -> laravel::Result<i64> {
    let user_id = user.id;
    let whiskeys = db::query!(
        "select count(distinct product_id) from tastings
        where user_id = {user_id} and not exists (
            select 1 from bottles
            where bottles.user_id = {user_id} and bottles.product_id = tastings.product_id and price is not null
        )"
    )
    .scalar::<i64>()
    .await?;
    Ok(whiskeys.unwrap_or(0))
}

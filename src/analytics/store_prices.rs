//! What the bottles on the shelf cost at store prices (story 7.13).

use laravel::db;
use laravel::numeric::Decimal;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::User;

#[derive(Debug, Serialize, db::FromRow)]
pub struct AtStorePrices {
    /// In whole dollars, and to $10 from $100 on, because it's an estimate. `None` when no bottle counts, which isn't
    /// the same as $0.
    pub total: Option<Decimal>,
    /// Sealed or open, with neither an own value nor a store price.
    pub not_counted: i64,
    /// Sealed or open, with an own value.
    pub own_values: i64,
    /// Of the store prices in the total. `None` when it has none.
    pub oldest_price_on: Option<Date>,
}

/// A bottle counts for its owner's own value, or else for the store price of a 750 ml bottle by its size.
pub async fn of(user: &User) -> laravel::Result<AtStorePrices> {
    let user_id = user.id;
    // Divided once, at the end: thirds that are cut off before adding can miss a half.
    db::query!(
        "with on_shelf as (
            select own_value, store_price, store_price_on,
                coalesce(own_value * 750, store_price * size_ml) as amount
            from bottles
            -- A suggestion that nobody approved has no store price.
            left join products on products.id = bottles.product_id and products.status = 'approved'
            where bottles.user_id = {user_id} and bottles.status <> 'finished'
        ), added as (
            select sum(amount) / 750 as total,
                count(*) filter (where amount is null) as not_counted,
                count(own_value) as own_values,
                min(store_price_on) filter (where own_value is null and store_price is not null) as oldest_price_on
            from on_shelf
        )
        select round(total, case when total < 100 then 0 else -1 end) as total,
            not_counted, own_values, oldest_price_on
        from added"
    )
    .select_one_as::<AtStorePrices>()
    .await?
    .ok_or_else(|| laravel::Error::msg("a sum always gives one row"))
}

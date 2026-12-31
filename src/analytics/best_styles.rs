//! Which styles someone rates best (story 7.12).

use laravel::db;
use laravel::numeric::Decimal;
use serde::Serialize;

use crate::models::{Style, User};

#[derive(Debug, Serialize)]
pub struct BestStyles {
    /// The most stars first, then the most whiskeys. The page puts equal ones in order, because it knows the names
    /// people see.
    pub chart: Option<Vec<RatedStyle>>,
    /// Rated whiskeys without a style.
    pub not_counted: i64,
}

#[derive(Debug, Serialize, db::FromRow)]
pub struct RatedStyle {
    pub style: Style,
    /// By stars before rounding, so two that look the same can still be 1 and 2. Equal ones share it.
    pub place: i64,
    /// The average of its whiskeys' own averages, to one decimal.
    pub stars: Decimal,
    /// Those they rated. One with several styles counts in each.
    pub whiskeys: i64,
}

/// With fewer styles that have 2 rated whiskeys, there's no chart.
const ENOUGH: usize = 2;

pub async fn of(user: &User) -> laravel::Result<BestStyles> {
    let styles = rated_twice(user).await?;
    Ok(BestStyles {
        chart: (styles.len() >= ENOUGH).then_some(styles),
        not_counted: rated_without_style(user).await?,
    })
}

async fn rated_twice(user: &User) -> laravel::Result<Vec<RatedStyle>> {
    let user_id = user.id;
    db::query!(
        "with rated as (
            select product_id, avg(stars) as stars
            from tastings where user_id = {user_id}
            group by product_id
        ), by_style as (
            -- 10 decimals: the database writes the same average with more or fewer digits, which then isn't a tie.
            select style, round(avg(stars), 10) as stars, count(*) as whiskeys
            from rated join products on products.id = product_id
            cross join lateral jsonb_array_elements_text(styles) as style
            group by style having count(*) >= 2
        )
        select style, dense_rank() over (order by stars desc) as place, round(stars, 1) as stars, whiskeys
        from by_style order by by_style.stars desc, whiskeys desc, style"
    )
    .select_as::<RatedStyle>()
    .await
}

async fn rated_without_style(user: &User) -> laravel::Result<i64> {
    let user_id = user.id;
    let whiskeys = db::query!(
        "select count(distinct product_id) from tastings join products on products.id = product_id
        where user_id = {user_id} and jsonb_array_length(styles) = 0"
    )
    .scalar::<i64>()
    .await?;
    Ok(whiskeys.unwrap_or(0))
}

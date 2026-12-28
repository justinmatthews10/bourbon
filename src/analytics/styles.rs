//! What kinds of whiskey fill the shelf (story 7.7).

use laravel::db;
use serde::Serialize;

use crate::models::{Style, User};

#[derive(Debug, Serialize)]
pub struct Styles {
    /// The most bottles first. The page puts equal ones in order, because it knows the names people see.
    pub chart: Option<Vec<StyleCount>>,
    /// Sealed or open bottles of a whiskey with a style.
    pub counted: i64,
    /// Sealed or open bottles of a whiskey without a style.
    pub not_counted: i64,
}

#[derive(Debug, Serialize)]
pub struct StyleCount {
    pub style: Style,
    /// One with several styles counts once in each.
    pub bottles: i64,
}

/// Bottles of one style, or of none.
#[derive(db::FromRow)]
struct Row {
    style: Option<Style>,
    bottles: i64,
    on_shelf: i64,
}

pub async fn of(user: &User) -> laravel::Result<Styles> {
    let user_id = user.id;
    let rows = db::query!(
        "with shelf as (
            select products.styles from bottles join products on products.id = bottles.product_id
            where bottles.user_id = {user_id} and bottles.status <> 'finished'
        )
        select style, count(*) as bottles, (select count(*) from shelf) as on_shelf
        from shelf left join lateral jsonb_array_elements_text(styles) as style on true
        group by style order by bottles desc, style"
    )
    .select_as::<Row>()
    .await?;

    let on_shelf = rows.first().map_or(0, |row| row.on_shelf);
    let mut not_counted = 0;
    let mut bars = Vec::new();
    for Row { style, bottles, .. } in rows {
        match style {
            Some(style) => bars.push(StyleCount { style, bottles }),
            None => not_counted = bottles,
        }
    }
    let is_enough = on_shelf >= 3 && !bars.is_empty();
    Ok(Styles {
        chart: is_enough.then_some(bars),
        counted: on_shelf - not_counted,
        not_counted,
    })
}

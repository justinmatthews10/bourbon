//! Whose whiskey fills the shelf (story 7.10).

use laravel::db;
use laravel::numeric::Decimal;
use serde::Serialize;

use crate::models::User;

#[derive(Debug, Serialize)]
pub struct Distilleries {
    pub chart: Option<Chart>,
}

#[derive(Debug, Serialize)]
pub struct Chart {
    /// At most 8, the most bottles first, then by name.
    pub distilleries: Vec<Distillery>,
    /// How many have as many bottles as the first one, itself and those that didn't fit included.
    pub tied: usize,
    /// Bottles whose maker bought the whiskey from someone else, or doesn't say.
    pub bought_in: Option<BoughtIn>,
}

#[derive(Debug, Serialize)]
pub struct Distillery {
    pub name: String,
    /// Sealed or open.
    pub bottles: i64,
    /// The average of all ratings of its whiskeys, to one decimal. `None` without any.
    pub stars: Option<Decimal>,
}

#[derive(Debug, Serialize)]
pub struct BoughtIn {
    pub bottles: i64,
    pub stars: Option<Decimal>,
}

/// Below this many bottles on the shelf there's no chart.
const MINIMUM: i64 = 3;

const MOST_BARS: usize = 8;

#[derive(db::FromRow)]
struct Row {
    is_bought_in: bool,
    name: String,
    bottles: i64,
    stars: Option<Decimal>,
}

pub async fn of(user: &User) -> laravel::Result<Distilleries> {
    let rows = on_shelf(user).await?;
    if rows.iter().map(|row| row.bottles).sum::<i64>() < MINIMUM {
        return Ok(Distilleries { chart: None });
    }
    Ok(Distilleries {
        chart: Some(chart(rows)),
    })
}

fn chart(rows: Vec<Row>) -> Chart {
    let mut bought_in = None;
    let mut distilleries = Vec::new();
    for Row {
        is_bought_in,
        name,
        bottles,
        stars,
    } in rows
    {
        if is_bought_in {
            bought_in = Some(BoughtIn { bottles, stars });
        } else {
            distilleries.push(Distillery { name, bottles, stars });
        }
    }
    let most = distilleries.first().map_or(0, |first| first.bottles);
    let tied = distilleries.iter().filter(|one| one.bottles == most).count();
    distilleries.truncate(MOST_BARS);
    Chart {
        distilleries,
        tied,
        bought_in,
    }
}

/// Every distillery with a bottle on the shelf. Its stars are over everything of it that they rated, on the shelf or not.
async fn on_shelf(user: &User) -> laravel::Result<Vec<Row>> {
    let user_id = user.id;
    // The catalog writes "sourced (MGP)" for a whiskey that was bought in. Those are one group, with an empty key.
    db::query!(
        "with mine as (
            select product_id, true as is_bottle, null::numeric as stars
            from bottles where user_id = {user_id} and status <> 'finished'
            union all
            select product_id, false, stars from tastings where user_id = {user_id}
        ), named as (
            select is_bottle, stars, distillery_name,
                case when lower(distillery_name) like 'sourced%' then '' else lower(distillery_name) end as key
            from mine join products on products.id = product_id
        )
        select key = '' as is_bought_in,
            mode() within group (order by distillery_name) filter (where is_bottle) as name,
            count(*) filter (where is_bottle) as bottles, round(avg(stars), 1) as stars
        from named group by key
        having count(*) filter (where is_bottle) > 0
        order by bottles desc, key"
    )
    .select_as::<Row>()
    .await
}

//! How long a bottle lasts once it's open (story 7.5).

use laravel::db;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::User;

#[derive(Debug, Serialize)]
pub struct BottleLife {
    pub chart: Option<Chart>,
    /// Finished without an opened date.
    pub not_counted: i64,
    /// The bottle that's been open the longest right now, also when there's no chart.
    pub longest_open: Option<LongestOpen>,
}

#[derive(Debug, Serialize)]
pub struct Chart {
    pub median_days: i64,
    /// Finished bottles that lasted under 30 days, 30 to 89, 90 to 179, 180 to 364, and 365 or more.
    pub bins: [i64; 5],
}

#[derive(Debug, Serialize, db::FromRow)]
pub struct LongestOpen {
    pub product_id: u64,
    pub name: String,
    pub opened_on: Date,
    pub days: i64,
}

/// Below this many finished bottles with both dates there's no chart.
const MINIMUM: i64 = 3;

#[derive(db::FromRow)]
struct Lives {
    counted: i64,
    not_counted: i64,
    /// `None` without a bottle that counts.
    median_days: Option<i64>,
    under_30: i64,
    from_30: i64,
    from_90: i64,
    from_180: i64,
    from_365: i64,
}

pub async fn of(user: &User) -> laravel::Result<BottleLife> {
    let lives = lives(user).await?;
    let (chart, not_counted) = lives.map_or((None, 0), |lives| (chart(&lives), lives.not_counted));
    Ok(BottleLife {
        chart,
        not_counted,
        longest_open: longest_open(user).await?,
    })
}

fn chart(lives: &Lives) -> Option<Chart> {
    if lives.counted < MINIMUM {
        return None;
    }
    Some(Chart {
        median_days: lives.median_days?,
        bins: [
            lives.under_30,
            lives.from_30,
            lives.from_90,
            lives.from_180,
            lives.from_365,
        ],
    })
}

async fn lives(user: &User) -> laravel::Result<Option<Lives>> {
    let user_id = user.id;
    // The two `percentile_disc` are the middle value counted from either end, the same one unless the number is even.
    // `percentile_cont` would give a float, and rounding one takes half a day to the even number.
    db::query!(
        "select count(days) as counted,
            count(*) - count(days) as not_counted,
            round((percentile_disc(0.5) within group (order by days)
                + percentile_disc(0.5) within group (order by days desc)) / 2.0)::bigint as median_days,
            count(*) filter (where days < 30) as under_30,
            count(*) filter (where days >= 30 and days < 90) as from_30,
            count(*) filter (where days >= 90 and days < 180) as from_90,
            count(*) filter (where days >= 180 and days < 365) as from_180,
            count(*) filter (where days >= 365) as from_365
        from (
            select finished_on - opened_on as days
            from bottles where user_id = {user_id} and status = 'finished'
        ) as lives"
    )
    .select_one_as()
    .await
}

async fn longest_open(user: &User) -> laravel::Result<Option<LongestOpen>> {
    let user_id = user.id;
    let today = laravel::time::today();
    // Someone's own today, when they open one, can be a day ahead of the server's.
    db::query!(
        "select products.id as product_id, products.name, bottles.opened_on,
            greatest({today}::date - bottles.opened_on, 0)::bigint as days
        from bottles join products on products.id = bottles.product_id
        where bottles.user_id = {user_id} and bottles.status = 'open'
        order by bottles.opened_on, products.name, products.id
        limit 1"
    )
    .select_one_as()
    .await
}

//! What someone spent in each of the last 12 months (story 7.2).

use laravel::db;
use laravel::numeric::Decimal;
use laravel::time::civil::Date;
use laravel::time::{ToSpan, today};
use serde::Serialize;

use crate::models::{Bottle, User};

#[derive(Debug, Serialize)]
pub struct Spending {
    pub chart: Option<Chart>,
    /// Bottles without a price, a purchase date, or both.
    pub not_counted: i64,
}

#[derive(Debug, Serialize)]
pub struct Chart {
    /// All 12, oldest first.
    pub months: Vec<Month>,
    /// Where in `months` the most was spent. `None` if everything was free.
    pub highest: Option<usize>,
}

#[derive(Debug, Serialize, db::FromRow)]
pub struct Month {
    /// Its first day.
    pub month: Date,
    pub spent: Decimal,
    /// Bottles with a price, $0 included.
    pub bottles: i64,
}

pub async fn of(user: &User) -> laravel::Result<Spending> {
    Ok(Spending {
        chart: chart(last_12_months(user).await?),
        not_counted: not_counted(user).await?,
    })
}

fn chart(months: Vec<Month>) -> Option<Chart> {
    if months.iter().filter(|month| month.bottles > 0).count() < 2 {
        return None;
    }
    let paid = months
        .iter()
        .enumerate()
        .filter(|(_, month)| month.spent > Decimal::from(0));
    // The last one of equal months, which is the latest.
    let highest = paid.max_by(|(_, one), (_, other)| one.spent.cmp(&other.spent));
    let highest = highest.map(|(place, _)| place);
    Some(Chart { months, highest })
}

/// This month and the 11 before, also those in which nothing was bought.
async fn last_12_months(user: &User) -> laravel::Result<Vec<Month>> {
    let user_id = user.id;
    let last = today().first_of_month();
    let first = last.checked_sub(11.months())?;
    let months = db::query!(
        "select start::date as month, coalesce(sum(price), 0.00) as spent, count(bottles.id) as bottles
        from generate_series({first}::date::timestamp, {last}::date::timestamp, interval '1 month') as start
        left join bottles on user_id = {user_id} and price is not null
            and purchase_date >= start and purchase_date < start + interval '1 month'
        group by start order by start"
    )
    .select_as::<Month>()
    .await?;
    Ok(months)
}

async fn not_counted(user: &User) -> laravel::Result<i64> {
    let incomplete = Bottle::price.is_null() | Bottle::purchase_date.is_null();
    Ok(i64::try_from(user.bottles().filter(incomplete).count().await?)?)
}

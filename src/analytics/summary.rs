//! What's on the shelf, and what it cost (story 7.1).

use laravel::db;
use laravel::numeric::Decimal;
use serde::Serialize;

use crate::models::User;

#[derive(Debug, Serialize, db::FromRow)]
pub struct Summary {
    pub sealed: i64,
    pub open: i64,
    pub finished: i64,
    /// For everything sealed or open. `None` when none of it has a price, which isn't the same as $0.
    pub paid: Option<Decimal>,
    /// Sealed or open, without a price.
    pub paid_not_counted: i64,
    /// The average of the open bottles' own figures. `None` without an open bottle that has a price.
    pub per_pour: Option<Decimal>,
    /// Open, without a price.
    pub per_pour_not_counted: i64,
}

/// `None` for someone who never had a bottle. A pour is 1.5 US fluid ounces, which is 44.36 ml.
pub async fn of(user: &User) -> laravel::Result<Option<Summary>> {
    let user_id = user.id;
    let summary = db::query!(
        "select
            count(*) filter (where status = 'sealed') as sealed,
            count(*) filter (where status = 'open') as open,
            count(*) filter (where status = 'finished') as finished,
            sum(price) filter (where status <> 'finished') as paid,
            count(*) filter (where status <> 'finished' and price is null) as paid_not_counted,
            round(avg(price * 44.36 / size_ml) filter (where status = 'open'), 2) as per_pour,
            count(*) filter (where status = 'open' and price is null) as per_pour_not_counted
        from bottles where user_id = {user_id}
        having count(*) > 0"
    )
    .select_one_as::<Summary>()
    .await?;
    Ok(summary)
}

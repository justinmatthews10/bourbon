//! What someone spent in each of the last 12 months (story 7.2).

use laravel::numeric::Decimal;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::User;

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

#[derive(Debug, Serialize)]
pub struct Month {
    /// Its first day.
    pub month: Date,
    pub spent: Decimal,
    /// Bottles with a price, $0 included.
    pub bottles: i64,
}

pub async fn of(_user: &User) -> laravel::Result<Spending> {
    Ok(Spending {
        chart: None,
        not_counted: 0,
    })
}

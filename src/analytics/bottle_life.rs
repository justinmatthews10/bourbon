//! How long a bottle lasts once it's open (story 7.5).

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

#[derive(Debug, Serialize)]
pub struct LongestOpen {
    pub product_id: u64,
    pub name: String,
    pub opened_on: Date,
    pub days: i64,
}

pub async fn of(_user: &User) -> laravel::Result<BottleLife> {
    Ok(BottleLife {
        chart: None,
        not_counted: 0,
        longest_open: None,
    })
}

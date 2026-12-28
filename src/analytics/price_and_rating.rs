//! Whether someone likes the expensive ones more (story 7.3).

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

pub async fn of(_user: &User) -> laravel::Result<PriceAndRating> {
    Ok(PriceAndRating {
        chart: None,
        not_counted: 0,
    })
}

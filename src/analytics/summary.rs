//! What's on the shelf, and what it cost (story 7.1).

use laravel::numeric::Decimal;
use serde::Serialize;

use crate::models::User;

#[derive(Debug, Serialize)]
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

/// `None` for someone who never had a bottle.
pub async fn of(_user: &User) -> laravel::Result<Option<Summary>> {
    Ok(None)
}

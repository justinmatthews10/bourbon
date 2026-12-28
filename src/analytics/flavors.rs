//! Which flavors someone's favorites have in common (story 7.4).

use serde::Serialize;

use crate::models::User;

#[derive(Debug, Serialize)]
pub struct Flavors {
    /// At most 8, the most used first.
    pub chart: Option<Vec<Flavor>>,
    /// Tastings of 4 stars and up.
    pub loved: i64,
    /// Those of them that have a flavor.
    pub tagged: i64,
}

#[derive(Debug, Serialize)]
pub struct Flavor {
    pub name: String,
    pub tastings: i64,
    /// Of all `loved` ones, in whole percent.
    pub percent: i64,
}

pub async fn of(_user: &User) -> laravel::Result<Flavors> {
    Ok(Flavors {
        chart: None,
        loved: 0,
        tagged: 0,
    })
}

//! How strong the bottles on the shelf are, and which range someone rates best (story 7.6).

use laravel::numeric::Decimal;
use serde::Serialize;

use crate::models::User;

#[derive(Debug, Serialize)]
pub struct Proof {
    pub chart: Option<Chart>,
}

#[derive(Debug, Serialize)]
pub struct Chart {
    /// Sealed or open bottles under 90 proof, 90 to 99, 100 to 109, 110 to 119, 120 to 129, and 130 or more.
    pub bins: [i64; 6],
    /// `None` while no range has 2 tastings.
    pub best_rated: Option<BestRated>,
}

#[derive(Debug, Serialize)]
pub struct BestRated {
    /// Where in `bins` it is.
    pub bin: usize,
    /// The average, to one decimal.
    pub stars: Decimal,
}

pub async fn of(_user: &User) -> laravel::Result<Proof> {
    Ok(Proof { chart: None })
}

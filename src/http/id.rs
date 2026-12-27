use std::num::TryFromIntError;

use serde::Deserialize;

/// A number in an address that the database can look up. One it can't hold is a 404, like any other that isn't there.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(try_from = "i64")]
pub struct Id(pub u64);

impl TryFrom<i64> for Id {
    type Error = TryFromIntError;

    fn try_from(id: i64) -> Result<Self, Self::Error> {
        u64::try_from(id).map(Self)
    }
}

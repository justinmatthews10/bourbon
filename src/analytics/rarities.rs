//! How hard to find the bottles on the shelf are (story 7.11).

use laravel::db;
use serde::Serialize;

use crate::models::{Availability, User};

#[derive(Debug, Serialize)]
pub struct Rarities {
    /// Sealed or open bottles that are Common, Uncommon, Rare, Epic, and Legendary.
    pub chart: Option<[i64; 5]>,
    /// Sealed or open bottles of a whiskey without a rarity.
    pub not_counted: i64,
}

/// Below this many bottles on the shelf there's no chart.
const MINIMUM: i64 = 3;

/// Bottles of one rarity, or of none.
#[derive(db::FromRow)]
struct Row {
    availability: Option<Availability>,
    bottles: i64,
}

pub async fn of(user: &User) -> laravel::Result<Rarities> {
    let user_id = user.id;
    let rows = db::query!(
        "select coalesce(releases.availability, products.availability) as availability, count(*) as bottles
        from bottles
        join products on products.id = bottles.product_id
        left join releases on releases.id = bottles.release_id
        where bottles.user_id = {user_id} and bottles.status <> 'finished'
        group by 1"
    )
    .select_as::<Row>()
    .await?;

    let mut bars = [0; 5];
    let mut not_counted = 0;
    for Row { availability, bottles } in rows {
        match availability {
            Some(availability) => bars[place(availability)] = bottles,
            None => not_counted = bottles,
        }
    }
    let counted: i64 = bars.iter().sum();
    let is_enough = counted + not_counted >= MINIMUM && counted > 0;
    Ok(Rarities {
        chart: is_enough.then_some(bars),
        not_counted,
    })
}

/// Where it stands in the chart, Common first.
pub fn place(availability: Availability) -> usize {
    match availability {
        Availability::Everyday => 0,
        Availability::Wide => 1,
        Availability::Limited => 2,
        Availability::Allocated => 3,
        Availability::Discontinued => 4,
    }
}

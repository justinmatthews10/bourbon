//! How strong the bottles on the shelf are, and which range someone rates best (story 7.6).

use laravel::db;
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

/// Below this many bottles on the shelf there's no chart.
const MINIMUM: i64 = 5;

#[derive(db::FromRow)]
struct Count {
    bin: i32,
    bottles: i64,
}

#[derive(db::FromRow)]
struct Best {
    bin: i32,
    stars: Decimal,
}

pub async fn of(user: &User) -> laravel::Result<Proof> {
    let bins = bottles(user).await?;
    if bins.iter().sum::<i64>() < MINIMUM {
        return Ok(Proof { chart: None });
    }
    let best_rated = best_rated(user).await?;
    Ok(Proof {
        chart: Some(Chart { bins, best_rated }),
    })
}

async fn bottles(user: &User) -> laravel::Result<[i64; 6]> {
    let user_id = user.id;
    // `width_bucket` gives 0 below the first number, 1 from there up to the second, and so on. As in `best_rated`.
    let counts = db::query!(
        "select width_bucket(coalesce(releases.proof, products.proof), array[90, 100, 110, 120, 130]::numeric[]) as bin,
            count(*) as bottles
        from bottles
        join products on products.id = bottles.product_id
        left join releases on releases.id = bottles.release_id
        where bottles.user_id = {user_id} and bottles.status <> 'finished'
        group by 1"
    )
    .select_as::<Count>()
    .await?;

    let mut bins = [0; 6];
    for count in counts {
        bins[usize::try_from(count.bin)?] = count.bottles;
    }
    Ok(bins)
}

/// Over everything they rated, on the shelf or not.
async fn best_rated(user: &User) -> laravel::Result<Option<BestRated>> {
    let user_id = user.id;
    let best = db::query!(
        "select width_bucket(coalesce(releases.proof, products.proof), array[90, 100, 110, 120, 130]::numeric[]) as bin,
            round(avg(tastings.stars), 1) as stars
        from tastings
        join products on products.id = tastings.product_id
        left join releases on releases.id = tastings.release_id
        where tastings.user_id = {user_id}
        group by 1
        having count(*) >= 2
        -- 10 decimals: the database writes the same average with more or fewer digits, which then isn't a tie.
        order by round(avg(tastings.stars), 10) desc, count(*) desc, 1
        limit 1"
    )
    .select_one_as::<Best>()
    .await?;
    best.map(|Best { bin, stars }| {
        Ok(BestRated {
            bin: usize::try_from(bin)?,
            stars,
        })
    })
    .transpose()
}

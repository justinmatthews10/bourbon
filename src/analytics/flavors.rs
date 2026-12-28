//! Which flavors someone's favorites have in common (story 7.4).

use laravel::db;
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

#[derive(Debug, Serialize, db::FromRow)]
pub struct Flavor {
    pub name: String,
    pub tastings: i64,
    /// Of all `loved` ones, in whole percent.
    pub percent: i64,
}

/// With fewer favorites that have a flavor, there's no chart.
const ENOUGH: i64 = 3;

#[derive(db::FromRow)]
struct Counts {
    loved: i64,
    tagged: i64,
}

pub async fn of(user: &User) -> laravel::Result<Flavors> {
    let Counts { loved, tagged } = counts(user).await?;
    let chart = if tagged < ENOUGH {
        None
    } else {
        Some(most_used(user, loved).await?)
    };
    Ok(Flavors { chart, loved, tagged })
}

async fn counts(user: &User) -> laravel::Result<Counts> {
    let user_id = user.id;
    let counts = db::query!(
        "select count(*) as loved,
            count(*) filter (
                where exists (select 1 from tasting_flavor_tags where tasting_id = tastings.id)
            ) as tagged
        from tastings where user_id = {user_id} and stars >= 4"
    )
    .select_one_as::<Counts>()
    .await?;
    Ok(counts.unwrap_or(Counts { loved: 0, tagged: 0 }))
}

/// `loved` is how many tastings the shares are of. It can't be 0.
async fn most_used(user: &User, loved: i64) -> laravel::Result<Vec<Flavor>> {
    let user_id = user.id;
    db::query!(
        "select flavor_tags.name, count(*) as tastings,
            round(100 * count(*)::numeric / {loved})::bigint as percent
        from tastings
        join tasting_flavor_tags on tasting_flavor_tags.tasting_id = tastings.id
        join flavor_tags on flavor_tags.id = tasting_flavor_tags.flavor_tag_id
        where tastings.user_id = {user_id} and tastings.stars >= 4
        group by flavor_tags.id, flavor_tags.name
        order by tastings desc, flavor_tags.name
        limit 8"
    )
    .select_as::<Flavor>()
    .await
}

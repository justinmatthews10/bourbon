//! What a friend's visible shelf says about their taste (story 8.12). It counts whiskeys, never bottles.
//!
//! Its own queries, not those in `analytics`: they count bottles, and whiskeys that aren't approved. Every number was
//! worked out by hand first, in docs/tech/friend-stats-expected.md.

use laravel::db::{self, Builder, Condition, col};
use laravel::numeric::Decimal;
use serde::Serialize;

use super::Friend;
use crate::analytics::rarities::place;
use crate::models::{Availability, FlavorTag, Product, ShelfState, Style, Tasting, User};
use crate::stash::listing::Shelf;
use crate::stash::tastings::latest_first;

#[derive(Debug, Serialize)]
pub struct Stats {
    /// Of whiskeys whose latest rating is 4 stars or more, the flavors of that rating. At most 8, the most used first.
    flavors: Vec<Named>,
    /// How many didn't fit.
    more_flavors: i64,
    /// One with several styles counts in each. The page puts equal ones in order, because it knows the names people see.
    styles: Vec<StyleCount>,
    /// Common, Uncommon, Rare, Epic and Legendary.
    rarities: [i64; 5],
    /// At most 8, the most whiskeys first, then by name.
    distilleries: Vec<Named>,
    /// How many didn't fit.
    more_distilleries: i64,
    /// Whiskeys whose maker bought them from someone else, or doesn't say. It isn't ranked. `None` without any.
    bought_in: Option<i64>,
}

#[derive(Debug, Serialize)]
struct Named {
    name: String,
    whiskeys: i64,
}

#[derive(db::FromRow)]
struct Row {
    name: String,
    whiskeys: i64,
    /// How many there are without the limit.
    total: i64,
}

#[derive(Debug, Serialize, db::FromRow)]
struct StyleCount {
    style: Style,
    whiskeys: i64,
}

const MOST_BARS: u64 = 8;

/// `None` when they keep the stash private.
pub async fn of(friend: &Friend, viewer: &User) -> laravel::Result<Option<Stats>> {
    if !friend.shares_stash() {
        return Ok(None);
    }
    let on_show = db::table("products").filter(on_visible_shelf(friend, viewer));
    let (flavors, more_flavors) = first(flavors(friend, on_show.clone())).await?;
    let (distilleries, more_distilleries) = first(distilleries(on_show.clone().filter(!is_bought_in()))).await?;
    let bought_in = on_show.clone().filter(is_bought_in()).count().await?;
    Ok(Some(Stats {
        flavors,
        more_flavors,
        styles: styles(on_show.clone()).await?,
        rarities: rarities(on_show).await?,
        distilleries,
        more_distilleries,
        bought_in: (bought_in > 0).then(|| bought_in.cast_signed()),
    }))
}

/// Inside a query about products: approved, and owned or tasted by a friend who shares the stash.
pub(super) fn on_visible_shelf(friend: &Friend, viewer: &User) -> Condition {
    let shelf = Shelf::of_friend(friend, viewer);
    shelf.holds(Some(ShelfState::Owned)) | shelf.holds(Some(ShelfState::Tasted))
}

/// The first of these, and how many more there are.
async fn first(names: Builder) -> laravel::Result<(Vec<Named>, i64)> {
    let rows: Vec<Row> = db::table(db::sub(names, "named"))
        .select(("name", "whiskeys", db::raw!("count(*) over ()").alias("total")))
        .order_by(col("whiskeys").desc())
        .order_by(db::raw!("lower(name)"))
        .limit(MOST_BARS)
        .get()
        .await?;
    let shown = i64::try_from(rows.len()).unwrap_or(i64::MAX);
    let more = rows.first().map_or(0, |row| row.total - shown);
    let named = rows
        .into_iter()
        .map(|Row { name, whiskeys, .. }| Named { name, whiskeys });
    Ok((named.collect(), more))
}

fn flavors(friend: &Friend, on_show: Builder) -> Builder {
    let latest = Tasting::query()
        .filter(Tasting::user_id.eq(friend.id()) & Tasting::product_id.eq(Product::id))
        .scope(latest_first)
        .limit(1)
        .select_column(Tasting::id);
    let liked = Tasting::query()
        .filter(Tasting::id.is_in(on_show.select([latest.alias("latest")])))
        .filter(Tasting::stars.ge(Decimal::from(4)))
        .select_column(Tasting::id);
    db::table("flavor_tags")
        .join(
            "tasting_flavor_tags as used",
            db::raw!("used.flavor_tag_id = flavor_tags.id"),
        )
        .filter(col("used.tasting_id").is_in(liked))
        .select((FlavorTag::name, col("*").count().alias("whiskeys")))
        .group_by([FlavorTag::name])
}

async fn styles(on_show: Builder) -> laravel::Result<Vec<StyleCount>> {
    let each = on_show.select([db::raw!("jsonb_array_elements_text(products.styles)").alias("style")]);
    db::table(db::sub(each, "listed"))
        .select(("style", col("*").count().alias("whiskeys")))
        .group_by(["style"])
        .order_by(col("whiskeys").desc())
        .order_by("style")
        .get()
        .await
}

/// Of the whiskey itself: which release of it they have doesn't matter. Every approved one has a rarity.
async fn rarities(on_show: Builder) -> laravel::Result<[i64; 5]> {
    let counts: Vec<(Availability, i64)> = on_show
        .select((Product::availability, col("*").count().alias("whiskeys")))
        .group_by([Product::availability])
        .get()
        .await?;
    let mut bars = [0; 5];
    for (availability, whiskeys) in counts {
        bars[place(availability)] = whiskeys;
    }
    Ok(bars)
}

/// Small and capital letters make no difference.
fn distilleries(on_show: Builder) -> Builder {
    on_show
        .select((
            db::raw!("mode() within group (order by distillery_name)").alias("name"),
            col("*").count().alias("whiskeys"),
        ))
        .group_by([db::raw!("lower(distillery_name)")])
}

/// The catalog writes "sourced (MGP)", as in `analytics::distilleries`.
fn is_bought_in() -> Condition {
    db::raw!("lower(distillery_name) like 'sourced%'").into()
}

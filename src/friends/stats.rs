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
    /// One with several styles counts in each. The page puts equal ones in order, because it knows the names people see.
    styles: Vec<StyleCount>,
    /// Common, Uncommon, Rare, Epic and Legendary.
    rarities: [i64; 5],
    /// At most 8, the most whiskeys first.
    distilleries: Vec<Named>,
}

#[derive(Debug, Serialize, db::FromRow)]
struct Named {
    name: String,
    whiskeys: i64,
}

#[derive(Debug, Serialize, db::FromRow)]
struct StyleCount {
    style: Style,
    whiskeys: i64,
}

const MOST_BARS: u64 = 8;

/// Under one name for all of them, as on the person's own stats page. The catalog writes "sourced (MGP)".
const BOUGHT_IN: &str = "Bought in or undisclosed";

/// `None` when they keep the stash private.
pub async fn of(friend: &Friend, viewer: &User) -> laravel::Result<Option<Stats>> {
    if !friend.shares_stash() {
        return Ok(None);
    }
    let on_show = db::table("products").filter(on_visible_shelf(friend, viewer));
    Ok(Some(Stats {
        flavors: flavors(friend, on_show.clone()).await?,
        styles: styles(on_show.clone()).await?,
        rarities: rarities(on_show.clone()).await?,
        distilleries: distilleries(on_show).await?,
    }))
}

/// Inside a query about products: approved, and owned or tasted by a friend who shares the stash.
pub(super) fn on_visible_shelf(friend: &Friend, viewer: &User) -> Condition {
    let shelf = Shelf::of_friend(friend, viewer);
    shelf.holds(Some(ShelfState::Owned)) | shelf.holds(Some(ShelfState::Tasted))
}

async fn flavors(friend: &Friend, on_show: Builder) -> laravel::Result<Vec<Named>> {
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
        .order_by(col("whiskeys").desc())
        .order_by(FlavorTag::name)
        .limit(MOST_BARS)
        .get()
        .await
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

async fn distilleries(on_show: Builder) -> laravel::Result<Vec<Named>> {
    let named = on_show.select([db::raw!(
        "case when lower(products.distillery_name) like 'sourced%' then {BOUGHT_IN}::text
            else products.distillery_name end"
    )
    .alias("name")]);
    db::table(db::sub(named, "listed"))
        .select((
            db::raw!("mode() within group (order by name)").alias("name"),
            col("*").count().alias("whiskeys"),
        ))
        .group_by([db::raw!("lower(listed.name)")])
        .order_by(col("whiskeys").desc())
        .order_by(db::raw!("lower(listed.name)"))
        .limit(MOST_BARS)
        .get()
        .await
}

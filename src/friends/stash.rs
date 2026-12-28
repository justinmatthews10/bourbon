//! A friend's profile and stash, as far as they share it (story 8.4).

use std::collections::HashMap;
use std::ops::Not;

use laravel::db::{self, Builder, Condition};
use laravel::numeric::Decimal;
use serde::Serialize;

use super::Friend;
use crate::models::{FlavorTag, Product, ShelfState, Tasting, User};
use crate::stash::listing::{self, Shelf};
use crate::stash::{shelf_lines, tastings};

/// What only a friend's stash can be asked, beside what one's own can.
#[laravel::query]
pub struct InCommon {
    /// Only what both have owned or tasted.
    #[default]
    common: bool,
}

/// What the page's address asks for, as far as the friend shares it.
#[derive(Serialize)]
pub struct Asked {
    #[serde(flatten)]
    pub on_shelf: listing::Asked,
    #[serde(skip_serializing_if = "Not::not")]
    common: bool,
}

#[derive(Serialize)]
pub struct Filters {
    #[serde(flatten)]
    on_shelf: listing::Filters,
    common: bool,
}

impl Asked {
    /// "In common" is about what both had, so it doesn't count on the wishlist.
    pub fn new(friend: &Friend, shelf: &Shelf, on_shelf: listing::Asked, InCommon { common }: InCommon) -> Self {
        let on_shelf = shelf.allowed(on_shelf);
        let common = common && friend.shares_stash() && on_shelf.only_state() != Some(ShelfState::Wishlist);
        Self { on_shelf, common }
    }

    pub fn filters(&self) -> Filters {
        Filters {
            on_shelf: self.on_shelf.filters(),
            common: self.common,
        }
    }
}

pub fn bourbons(viewer: &User, shelf: &Shelf, asked: &Asked) -> Builder<Product> {
    shelf.bourbons(&asked.on_shelf).when(asked.common, |query| {
        query
            .filter(shelf.holds(Some(ShelfState::Owned)) | shelf.holds(Some(ShelfState::Tasted)))
            .filter(was_had_by(viewer))
    })
}

/// A rating counts too, for a whiskey that went on the wishlist since.
fn was_had_by(viewer: &User) -> Condition {
    let viewer_id = viewer.id;
    db::raw!(
        "products.id in (
            select product_id from shelf_entries where user_id = {viewer_id} and state in ('owned', 'tasted')
            union all
            select product_id from tastings where user_id = {viewer_id}
        )"
    )
    .into()
}

/// How many are under each tab. `None` for what they keep private.
#[derive(Serialize)]
pub struct Totals {
    owned: Option<i64>,
    tasted: Option<i64>,
    wishlist: Option<i64>,
}

pub async fn totals(friend: &Friend, shelf: &Shelf) -> laravel::Result<Totals> {
    let counts = shelf.totals().await?;
    let of = |state| {
        counts
            .iter()
            .find(|(counted, _)| *counted == state)
            .map_or(0, |(_, count)| *count)
    };
    let count = |state, shared: bool| shared.then(|| of(state));
    Ok(Totals {
        owned: count(ShelfState::Owned, friend.shares_stash()),
        tasted: count(ShelfState::Tasted, friend.shares_stash()),
        wishlist: count(ShelfState::Wishlist, friend.shares_wishlist()),
    })
}

#[derive(Serialize)]
struct Shares {
    stash: bool,
    wishlist: bool,
}

#[derive(Serialize)]
struct Counts {
    owned: i64,
    tasted: i64,
}

/// What the top of the page says.
#[derive(Serialize)]
pub struct Profile {
    friend: Friend,
    shares: Shares,
    /// `None` when they keep the stash private.
    counts: Option<Counts>,
    flavors: Vec<String>,
}

pub async fn profile(friend: &Friend, shelf: &Shelf, totals: &Totals) -> laravel::Result<Profile> {
    let counts = totals.owned.zip(totals.tasted);
    Ok(Profile {
        friend: friend.clone(),
        shares: Shares {
            stash: friend.shares_stash(),
            wishlist: friend.shares_wishlist(),
        },
        counts: counts.map(|(owned, tasted)| Counts { owned, tasted }),
        flavors: flavors(friend, shelf).await?,
    })
}

/// The 5 they use most on tastings of 4 stars and up, of whiskeys that friends can see.
async fn flavors(friend: &Friend, shelf: &Shelf) -> laravel::Result<Vec<String>> {
    if !friend.shares_stash() {
        return Ok(Vec::new());
    }
    let shown = Product::query().filter(shelf.holds(None)).select_column(Product::id);
    let liked = Tasting::query()
        .filter(Tasting::user_id.eq(friend.id()) & Tasting::stars.ge(Decimal::from(4)))
        .filter(Tasting::product_id.is_in(shown))
        .select_column(Tasting::id);
    db::table("flavor_tags")
        .join(
            "tasting_flavor_tags as used",
            db::raw!("used.flavor_tag_id = flavor_tags.id"),
        )
        .filter(db::col("used.tasting_id").is_in(liked))
        .group_by([FlavorTag::id])
        .order_by(db::col("*").count().desc())
        .order_by(FlavorTag::id)
        .limit(5)
        .pluck("flavor_tags.name")
        .await
}

/// What the person looking has of a whiskey themselves.
#[derive(Serialize)]
pub struct Mine {
    state: ShelfState,
    /// Their latest, "0.5" to "5".
    rating: Option<String>,
}

/// By whiskey id, for those of `product_ids` that are on the viewer's own shelf.
pub async fn mine(viewer: &User, product_ids: &[u64]) -> laravel::Result<HashMap<u64, Mine>> {
    let ratings = tastings::ratings(viewer, product_ids).await?;
    let lines = shelf_lines(viewer, product_ids).await?;
    Ok(lines
        .into_values()
        .map(|line| {
            let rating = ratings.get(&line.product_id);
            let mine = Mine {
                state: line.state,
                rating: rating.map(|rating| rating.latest.normalized().to_string()),
            };
            (line.product_id, mine)
        })
        .collect())
}

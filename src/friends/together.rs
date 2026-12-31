//! What the person and one friend have for each other (story 8.11). It's only for the person looking: nothing here is
//! kept, and the friend isn't told.

use laravel::db::{self, Builder, Condition, col};
use laravel::numeric::Decimal;
use serde::Serialize;

use super::Friend;
use super::compare::Overlap;
use super::stats::on_visible_shelf;
use crate::models::{Product, ShelfState, User};
use crate::stash::listing::Shelf;
use crate::stash::tastings::latest_stars;

const MOST: u64 = 5;
const MOST_RATED: u64 = 10;

/// A list is `None` when it needs something the friend keeps private.
#[derive(Debug)]
pub struct Together {
    /// They own it, and it's on my wishlist. Their highest rated first.
    pub you_want: Option<First<Bottles>>,
    /// I have a sealed or open bottle, and it's on their wishlist. By name.
    pub they_want: Option<First<Bottles>>,
    /// Furthest apart first.
    pub both_rated: Option<First<Ratings>>,
    /// Their latest is 4 stars or more, and it isn't on my shelf at all. The highest first.
    pub favorites: Option<First<Favorite>>,
}

/// The start of a list, and how many didn't fit.
#[derive(Debug)]
pub struct First<T> {
    pub whiskeys: Vec<Whiskey<T>>,
    pub more: i64,
}

#[derive(Debug)]
pub struct Whiskey<T> {
    pub product_id: u64,
    pub facts: T,
}

#[derive(Debug, Serialize)]
pub struct Bottles {
    /// Of whoever has it.
    sealed: i64,
    open: i64,
    /// The friend's latest. `None` without one, or when it's about something of mine.
    stars: Option<String>,
}

/// The latest of each.
#[derive(Debug, Serialize)]
pub struct Ratings {
    mine: String,
    theirs: String,
}

#[derive(Debug, Serialize)]
pub struct Favorite {
    stars: String,
}

impl Together {
    /// Of every whiskey in it. One can be there twice.
    pub fn product_ids(&self) -> Vec<u64> {
        fn ids<T>(list: Option<&First<T>>) -> impl Iterator<Item = u64> {
            let whiskeys = list.into_iter().flat_map(|first| &first.whiskeys);
            whiskeys.map(|whiskey| whiskey.product_id)
        }
        ids(self.you_want.as_ref())
            .chain(ids(self.they_want.as_ref()))
            .chain(ids(self.both_rated.as_ref()))
            .chain(ids(self.favorites.as_ref()))
            .collect()
    }
}

pub async fn together(viewer: &User, friend: &Friend) -> laravel::Result<Together> {
    let they_want = if friend.shares_wishlist() {
        Some(they_want(viewer, friend).await?)
    } else {
        None
    };
    if !friend.shares_stash() {
        return Ok(Together {
            you_want: None,
            they_want,
            both_rated: None,
            favorites: None,
        });
    }
    Ok(Together {
        you_want: Some(you_want(viewer, friend).await?),
        they_want,
        both_rated: Some(both_rated(viewer, friend).await?),
        favorites: Some(favorites(viewer, friend).await?),
    })
}

async fn you_want(viewer: &User, friend: &Friend) -> laravel::Result<First<Bottles>> {
    let whiskeys = rated(viewer, friend, Overlap::Want.between(viewer, friend)).scope(their_highest_first);
    let rows = first_rows(whiskeys, MOST).await?;
    with_bottles(&Shelf::of_friend(friend, viewer), rows).await
}

async fn they_want(viewer: &User, friend: &Friend) -> laravel::Result<First<Bottles>> {
    let own = Shelf::own(viewer);
    let wanted = Shelf::of_friend(friend, viewer).holds(Some(ShelfState::Wishlist));
    // Without ratings: theirs would be part of the stash, which has its own switch.
    let whiskeys = db::table("products")
        .filter(wanted & own.holds(Some(ShelfState::Owned)))
        .select((
            Product::id,
            "products.name_key",
            db::raw!("null::numeric").alias("mine"),
            db::raw!("null::numeric").alias("theirs"),
        ));
    let rows = first_rows(db::table(db::sub(whiskeys, "listed")), MOST).await?;
    with_bottles(&own, rows).await
}

async fn both_rated(viewer: &User, friend: &Friend) -> laravel::Result<First<Ratings>> {
    let whiskeys = rated(viewer, friend, on_visible_shelf(friend, viewer))
        .filter(col("mine").is_not_null() & col("theirs").is_not_null())
        .order_by(db::raw!("abs(mine - theirs)").desc());
    let rows = first_rows(whiskeys, MOST_RATED).await?;
    Ok(First::of(rows, |row| {
        Some(Ratings {
            mine: in_words(row.mine.as_ref()?),
            theirs: in_words(row.theirs.as_ref()?),
        })
    }))
}

async fn favorites(viewer: &User, friend: &Friend) -> laravel::Result<First<Favorite>> {
    let whiskeys = rated(viewer, friend, Overlap::New.between(viewer, friend))
        .filter(col("theirs").ge(Decimal::from(4)))
        .scope(their_highest_first);
    let rows = first_rows(whiskeys, MOST).await?;
    Ok(First::of(rows, |row| {
        Some(Favorite {
            stars: in_words(row.theirs.as_ref()?),
        })
    }))
}

/// These whiskeys with the latest rating of both, `mine` and `theirs`. Only for a friend who shares the stash.
fn rated(viewer: &User, friend: &Friend, whiskeys: Condition) -> Builder {
    let whiskeys = db::table("products").filter(whiskeys).select((
        Product::id,
        "products.name_key",
        latest_stars(viewer.id).alias("mine"),
        latest_stars(friend.id()).alias("theirs"),
    ));
    db::table(db::sub(whiskeys, "listed"))
}

fn their_highest_first(whiskeys: Builder) -> Builder {
    whiskeys
        .order_by(db::raw!("theirs is null"))
        .order_by(col("theirs").desc())
}

#[derive(db::FromRow)]
struct Row {
    id: u64,
    mine: Option<Decimal>,
    theirs: Option<Decimal>,
    /// How many there are without the limit.
    total: i64,
}

/// Equal ones go by name.
async fn first_rows(whiskeys: Builder, most: u64) -> laravel::Result<Vec<Row>> {
    whiskeys
        .select(("id", "mine", "theirs", db::raw!("count(*) over ()").alias("total")))
        .order_by("name_key")
        .order_by("id")
        .limit(most)
        .get()
        .await
}

impl<T> First<T> {
    fn of(rows: Vec<Row>, facts: impl Fn(&Row) -> Option<T>) -> Self {
        let shown = i64::try_from(rows.len()).unwrap_or(i64::MAX);
        let more = rows.first().map_or(0, |row| row.total - shown);
        let whiskeys = rows.iter().filter_map(|row| {
            Some(Whiskey {
                product_id: row.id,
                facts: facts(row)?,
            })
        });
        Self {
            whiskeys: whiskeys.collect(),
            more,
        }
    }
}

async fn with_bottles(shelf: &Shelf, rows: Vec<Row>) -> laravel::Result<First<Bottles>> {
    let ids: Vec<_> = rows.iter().map(|row| row.id).collect();
    let lines = shelf.lines(&ids).await?;
    Ok(First::of(rows, |row| {
        let line = lines.get(&row.id)?;
        Some(Bottles {
            sealed: line.sealed,
            open: line.open,
            stars: row.theirs.as_ref().map(in_words),
        })
    }))
}

/// "4.5", and "4" for four.
fn in_words(stars: &Decimal) -> String {
    stars.normalized().to_string()
}

//! What friends did lately (stories 8.5 and 8.13).
//!
//! Read from the ratings, bottles and shelves themselves, so undoing or removing something takes it out of its line, and
//! the line away with the last of them.

use std::collections::{HashMap, HashSet};

use laravel::db::{self, Raw};
use laravel::prelude::*;
use laravel::time::civil::{Date, Time};
use laravel::time::tz::TimeZone;
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

use super::compare::{self, Mark};
use super::{Friend, friends};
use crate::http::handlers::catalog::{self, ProductSummary};
use crate::models::{Product, User};

const DAYS: i64 = 90;
const LINES_PER_PAGE: i64 = 30;
const LATEST: i64 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Added,
    /// Their first bottle of something that was on their wishlist.
    Found,
    Rated,
    Wished,
}

#[derive(Serialize)]
struct NewsWhiskey {
    product: ProductSummary,
    mark: Option<Mark>,
    /// "0.5" to "5", of a rating entered that day.
    stars: Option<String>,
    /// Only if it isn't the line's own day.
    tasted_on: Option<Date>,
}

#[derive(Serialize)]
pub struct Line {
    /// The same line keeps the same one, so the page can tell them apart.
    key: String,
    friend: Friend,
    /// The day it was entered, where the person looking is.
    day: Date,
    kind: Kind,
    /// By name. One, or for `Added` and `Wished` everything of that day.
    whiskeys: Vec<NewsWhiskey>,
}

/// Newest first, one page at a time.
#[derive(Serialize)]
pub struct Feed {
    pub lines: Vec<Line>,
    pub page: u64,
    pub last_page: u64,
}

/// What the database knows of a whiskey in a line.
#[derive(Deserialize)]
struct Part {
    product_id: u64,
    stars: Option<String>,
    tasted_on: Option<Date>,
}

/// A line as the database puts it together.
#[derive(db::FromRow)]
struct Row {
    key: String,
    kind: Kind,
    user_id: u64,
    day: Date,
    #[db(json)]
    parts: Vec<Part>,
    page: i64,
    last_page: i64,
}

/// The newest few, for the Friends page.
pub async fn latest(viewer: &User, friends: &[Friend], zone: &TimeZone) -> laravel::Result<Vec<Line>> {
    Ok(pages_of(LATEST, viewer, friends, 1, zone).await?.lines)
}

/// A page past the end shows the last one.
pub async fn page(viewer: &User, friends: &[Friend], page: u64, zone: &TimeZone) -> laravel::Result<Feed> {
    pages_of(LINES_PER_PAGE, viewer, friends, page, zone).await
}

async fn pages_of(size: i64, viewer: &User, friends: &[Friend], page: u64, zone: &TimeZone) -> laravel::Result<Feed> {
    // The database can't hold a higher number.
    let asked = i64::try_from(page).unwrap_or(i64::MAX).max(1);
    let placed = db::table(db::sub(lines(friends, zone)?, "lines")).select([
        // No two lines have all of these the same, so the order never changes between two pages.
        db::raw!("*, row_number() over (order by latest desc, kind, user_id, alone desc) as place"),
        db::raw!("concat_ws('-', kind, user_id, day, alone) as key"),
        db::raw!("(count(*) over () - 1) / {size} + 1 as last_page"),
    ]);
    let rows: Vec<Row> = db::table(db::sub(placed, "placed"))
        .select([db::raw!("*, (place - 1) / {size} + 1 as page")])
        .filter(db::raw!("(place - 1) / {size} + 1 = least({asked}, last_page)"))
        .order_by("place")
        .get()
        .await?;

    let (page, last_page) = rows.first().map_or((1, 1), |row| (row.page, row.last_page));
    Ok(Feed {
        lines: with_whiskeys(viewer, friends, rows).await?,
        page: page.unsigned_abs(),
        last_page: last_page.unsigned_abs(),
    })
}

/// First everything about the same whiskey, friend and day is put together: found beats added, and added beats rated. A
/// wish stays apart. Then what's still added is one line for each friend and day, and so are the wishes.
fn lines(friends: &[Friend], zone: &TimeZone) -> laravel::Result<db::Builder> {
    let whiskeys = db::table(news(friends, zone)?)
        .select([
            db::raw!("user_id, day, product_id, name_key, max(created_at) as latest"),
            db::raw!(
                "case
                    when bool_or(kind = 'found') then 'found'
                    when bool_or(kind = 'added') then 'added'
                    else min(kind)
                end as kind"
            ),
            // The latest rating, as in `stash::tastings::latest_first`.
            db::raw!(
                "(array_agg(stars order by tasted_on desc, rating_id desc) filter (where kind = 'rated'))[1] as stars"
            ),
            db::raw!("nullif(max(tasted_on), day) as tasted_on"),
        ])
        .group_by([db::raw!("user_id, day, product_id, name_key, kind = 'wished'")]);
    // The whiskey of a line that's only ever about one, otherwise 0.
    let whiskeys = db::table(db::sub(whiskeys, "whiskeys")).select([db::raw!(
        "*, case when kind in ('found', 'rated') then product_id else 0 end as alone"
    )]);
    Ok(db::table(db::sub(whiskeys, "whiskeys"))
        .select([
            db::raw!("kind, user_id, day, alone, max(latest) as latest"),
            db::raw!(
                "json_agg(
                    json_build_object(
                        'product_id', product_id, 'stars', trim_scale(stars)::text, 'tasted_on', tasted_on
                    ) order by name_key, product_id
                ) as parts"
            ),
        ])
        .group_by(["kind", "user_id", "day", "alone"]))
}

/// Everything a page shows of the lines, in the same number of queries however many there are.
async fn with_whiskeys(viewer: &User, friends: &[Friend], rows: Vec<Row>) -> laravel::Result<Vec<Line>> {
    let ids: HashSet<_> = rows
        .iter()
        .flat_map(|row| &row.parts)
        .map(|part| part.product_id)
        .collect();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<_> = ids.into_iter().collect();
    let products = Product::query()
        .filter(Product::id.is_in(&ids))
        .with(Product::image)
        .get()
        .await?;
    let photo_urls = catalog::photo_urls(&products).await?;
    let marks = compare::marks(viewer, &ids).await?;
    let products: HashMap<_, _> = products.iter().map(|product| (product.id, product)).collect();
    let friends: HashMap<_, _> = friends.iter().map(|friend| (friend.id(), friend)).collect();

    let whiskey = |part: Part| {
        let id = part.product_id;
        Some(NewsWhiskey {
            product: ProductSummary::new(products.get(&id)?, photo_urls.get(&id).cloned()),
            mark: marks.get(&id).copied(),
            stars: part.stars,
            tasted_on: part.tasted_on,
        })
    };
    let line = |row: Row| {
        Some(Line {
            key: row.key,
            friend: (*friends.get(&row.user_id)?).clone(),
            day: row.day,
            kind: row.kind,
            whiskeys: row.parts.into_iter().filter_map(whiskey).collect(),
        })
    };
    Ok(rows.into_iter().filter_map(line).collect())
}

/// Everything these friends share from the last 90 days, one row for each rating, bottle and wish. The only place that
/// says what counts as news, so the dot can't be about something the feed doesn't show.
///
/// The first day is there in full, so its lines don't change in the course of today.
fn news(friends: &[Friend], zone: &TimeZone) -> laravel::Result<Raw> {
    let first_day = laravel::now()
        .with_time_zone(zone.clone())
        .date()
        .checked_sub(DAYS.days())?;
    let starts = day_starts(first_day, zone)?;
    let from = starts[0];
    // Nobody has id 0. Without it a list could be empty, which the database doesn't take.
    let sharing = |shares: fn(&Friend) -> bool| -> Vec<u64> {
        let ids = friends.iter().filter(|friend| shares(friend)).map(Friend::id);
        ids.chain([0]).collect()
    };
    let stash = sharing(Friend::shares_stash);
    let wishlist = sharing(Friend::shares_wishlist);

    Ok(db::raw!(
        "(
            select items.*,
                {first_day}::date + width_bucket(items.created_at, array[{...starts}]::timestamptz[]) - 1 as day,
                products.name_key
            from (
                select 'rated' as kind, tastings.id as rating_id, tastings.user_id, tastings.product_id,
                    tastings.created_at, tastings.stars, tastings.tasted_on
                from tastings
                join shelf_entries as entries using (user_id, product_id)
                where user_id in ({...stash}) and (entries.state <> 'wishlist' or user_id in ({...wishlist}))
                union all
                select case when is_found then 'found' else 'added' end, null,
                    user_id, product_id, bottles.created_at, null, null
                from bottles
                join shelf_entries as entries using (user_id, product_id)
                cross join lateral (
                    select entries.state_before_bottles is not distinct from 'wishlist'
                        and user_id in ({...wishlist})
                        and not exists (
                            select 1 from bottles as earlier
                            where earlier.user_id = bottles.user_id and earlier.product_id = bottles.product_id
                                and earlier.id < bottles.id and earlier.status <> 'finished'
                        ) as is_found
                ) as first_bottle
                where user_id in ({...stash}) and bottles.status <> 'finished'
                union all
                select 'wished', null, user_id, product_id, created_at, null, null
                from shelf_entries
                where user_id in ({...wishlist}) and state = 'wishlist'
            ) as items
            join products on products.id = items.product_id and products.status = 'approved'
            where items.created_at >= {from}
        ) as news"
    ))
}

/// When each day of the news begins there, up to today. Not left to the database, which can lack a zone the browser
/// knows.
fn day_starts(first_day: Date, zone: &TimeZone) -> laravel::Result<Vec<Timestamp>> {
    (0..=DAYS)
        .map(|day| Ok(zone.to_timestamp(first_day.checked_add(day.days())?.to_datetime(Time::midnight()))?))
        .collect()
}

/// Whether there's something newer than when the person last opened Friends. For the dot in the navigation, so it runs on
/// every page, after the page's own work: ask the database when that was, because `user` can be from before it.
pub async fn any_new(user: &User, zone: &TimeZone) -> laravel::Result<bool> {
    let friends = friends(user).await?;
    if friends.is_empty() {
        return Ok(false);
    }
    let user_id = user.id;
    db::table(news(&friends, zone)?)
        .filter(db::raw!(
            "created_at > coalesce((select friends_seen_at from users where id = {user_id}), '-infinity')"
        ))
        .exists()
        .await
}

/// The person has Friends or its news open now.
pub async fn seen(user: &User) -> laravel::Result<()> {
    let (user_id, now) = (user.id, laravel::now().timestamp());
    db::query!("update users set friends_seen_at = {now} where id = {user_id}")
        .update()
        .await?;
    Ok(())
}

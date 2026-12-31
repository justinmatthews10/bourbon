//! What friends did lately (story 8.5).
//!
//! Read from the ratings, bottles and shelves themselves, so undoing or removing something takes its line away too.

use std::collections::HashMap;

use laravel::db::{self, Raw};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::time::{ToSpan, today};
use serde::{Deserialize, Serialize};

use super::{Friend, friends};
use crate::models::User;

const DAYS: i64 = 90;
const LINES_PER_PAGE: i64 = 30;

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FeedWhiskey {
    id: u64,
    name: String,
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum News {
    Rated {
        whiskey: FeedWhiskey,
        /// "0.5" to "5".
        stars: String,
        /// Only if it isn't the line's own day.
        tasted_on: Option<Date>,
    },
    /// Everything they added that day, however many bottles.
    Added {
        bottles: i64,
        whiskeys: Vec<FeedWhiskey>,
    },
    Wished {
        whiskeys: Vec<FeedWhiskey>,
    },
    /// Their first bottle of something that was on their wishlist.
    Found {
        whiskey: FeedWhiskey,
    },
}

#[derive(Debug, Serialize)]
pub struct Line {
    /// The same line keeps the same one, so the page can tell them apart.
    key: String,
    friend: Friend,
    /// The day it was entered, in UTC.
    day: Date,
    #[serde(flatten)]
    news: News,
}

/// Newest first, one page at a time.
#[derive(Debug, Serialize)]
pub struct Feed {
    lines: Vec<Line>,
    page: u64,
    last_page: u64,
}

/// A line as the database puts it together.
#[derive(db::FromRow)]
struct Row {
    kind: Kind,
    user_id: u64,
    day: Date,
    alone: u64,
    entries: i64,
    /// By name. One with several bottles is in here several times.
    #[db(json)]
    whiskeys: Vec<FeedWhiskey>,
    stars: Option<Decimal>,
    tasted_on: Option<Date>,
    page: i64,
    last_page: i64,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Rated,
    Added,
    Wished,
    Found,
}

/// The newest few, for the Friends page.
pub async fn latest(_viewer: &User, _friends: &[Friend]) -> laravel::Result<Vec<Line>> {
    Ok(Vec::new())
}

/// A page past the end shows the last one.
pub async fn page(_viewer: &User, friends: &[Friend], page: u64) -> laravel::Result<Feed> {
    // The database can't hold a higher number.
    let asked = i64::try_from(page).unwrap_or(i64::MAX).max(1);
    let lines = db::table(news(friends)?)
        .select([
            db::raw!("kind, user_id, day, alone, count(*) as entries, max(created_at) as latest"),
            db::raw!(
                "json_agg(json_build_object('id', product_id, 'name', name) order by name_key, product_id) as whiskeys"
            ),
            db::raw!("max(stars) as stars, max(tasted_on) as tasted_on"),
        ])
        .group_by(["kind", "user_id", "day", "alone"]);
    let placed = db::table(db::sub(lines, "lines")).select([
        db::raw!("*, row_number() over (order by latest desc, kind, user_id, alone desc) as place"),
        db::raw!("(count(*) over () - 1) / {LINES_PER_PAGE} + 1 as last_page"),
    ]);
    let rows: Vec<Row> = db::table(db::sub(placed, "placed"))
        .select([db::raw!("*, (place - 1) / {LINES_PER_PAGE} + 1 as page")])
        .filter(db::raw!(
            "(place - 1) / {LINES_PER_PAGE} + 1 = least({asked}, last_page)"
        ))
        .order_by("place")
        .get()
        .await?;

    let (page, last_page) = rows.first().map_or((1, 1), |row| (row.page, row.last_page));
    let friends: HashMap<_, _> = friends.iter().map(|friend| (friend.id(), friend)).collect();
    let lines = rows
        .into_iter()
        .filter_map(|row| {
            let friend = friends.get(&row.user_id)?;
            line(row, (*friend).clone())
        })
        .collect();
    Ok(Feed {
        lines,
        page: page.unsigned_abs(),
        last_page: last_page.unsigned_abs(),
    })
}

/// `None` never happens: a row has at least one whiskey, and a rating has stars.
fn line(row: Row, friend: Friend) -> Option<Line> {
    let Row {
        kind,
        day,
        mut whiskeys,
        ..
    } = row;
    let person = friend.id();
    let (key, news) = match kind {
        Kind::Rated => (
            format!("rated-{}", row.alone),
            News::Rated {
                whiskey: whiskeys.pop()?,
                stars: row.stars?.normalized().to_string(),
                tasted_on: row.tasted_on.filter(|tasted_on| *tasted_on != day),
            },
        ),
        Kind::Found => (
            format!("found-{person}-{}", row.alone),
            News::Found {
                whiskey: whiskeys.pop()?,
            },
        ),
        Kind::Added => {
            whiskeys.dedup();
            let bottles = row.entries;
            (format!("added-{person}-{day}"), News::Added { bottles, whiskeys })
        }
        Kind::Wished => (format!("wished-{person}-{day}"), News::Wished { whiskeys }),
    };
    Some(Line { key, friend, day, news })
}

/// Everything these friends share from the last 90 days, one row for each rating, bottle and wish. The only place that
/// says what counts as news, so the dot can't be about something the feed doesn't show.
///
/// Rows with the same `kind`, `user_id`, `day` and `alone` are one line. The first day is there in full, so its lines
/// don't change in the course of today.
fn news(friends: &[Friend]) -> laravel::Result<Raw> {
    let first_day = today().checked_sub(DAYS.days())?;
    // Nobody has id 0. Without it a list could be empty, which the database doesn't take.
    let sharing = |shares: fn(&Friend) -> bool| -> Vec<u64> {
        let ids = friends.iter().filter(|friend| shares(friend)).map(Friend::id);
        ids.chain([0]).collect()
    };
    let stash = sharing(Friend::shares_stash);
    let wishlist = sharing(Friend::shares_wishlist);

    Ok(db::raw!(
        "(
            select items.*, (items.created_at at time zone 'UTC')::date as day, products.name, products.name_key
            from (
                select 'rated' as kind, tastings.id as alone, tastings.user_id, tastings.product_id,
                    tastings.created_at, tastings.stars, tastings.tasted_on
                from tastings
                join shelf_entries as entries using (user_id, product_id)
                where user_id in ({...stash}) and (entries.state <> 'wishlist' or user_id in ({...wishlist}))
                union all
                select case when is_found then 'found' else 'added' end, case when is_found then product_id else 0 end,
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
                select 'wished', 0, user_id, product_id, created_at, null, null
                from shelf_entries
                where user_id in ({...wishlist}) and state = 'wishlist'
            ) as items
            join products on products.id = items.product_id and products.status = 'approved'
            where items.created_at >= {first_day}::date::timestamp at time zone 'UTC'
        ) as news"
    ))
}

/// Whether there's something newer than when the person last opened Friends. For the dot in the navigation, so it runs on
/// every page, after the page's own work: ask the database when that was, because `user` can be from before it.
pub async fn any_new(user: &User) -> laravel::Result<bool> {
    let friends = friends(user).await?;
    if friends.is_empty() {
        return Ok(false);
    }
    let user_id = user.id;
    db::table(news(&friends)?)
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

//! What friends did lately (story 8.5).

use laravel::time::civil::Date;
use serde::Serialize;

use super::Friend;
use crate::models::User;

#[derive(Debug, Serialize)]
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

pub async fn page(_friends: &[Friend], _page: u64) -> laravel::Result<Feed> {
    Ok(Feed {
        lines: Vec::new(),
        page: 1,
        last_page: 1,
    })
}

/// Whether there's something newer than when the person last opened Friends. For the dot in the navigation, so it runs on
/// every page, after the page's own work: ask the database when that was, because `user` can be from before it.
pub async fn any_new(_user: &User) -> laravel::Result<bool> {
    Ok(false)
}

/// The person has the Friends page open now.
pub async fn seen(_user: &User) -> laravel::Result<()> {
    Ok(())
}

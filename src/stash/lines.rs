use std::collections::HashMap;

use laravel::db;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::{ShelfState, User};

/// What lists of bourbons say about one that's on the person's shelf.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, db::FromRow)]
pub struct ShelfLine {
    #[serde(skip)]
    pub product_id: u64,
    pub state: ShelfState,
    pub sealed: i64,
    pub open: i64,
    pub finished: i64,
    pub last_finished_on: Option<Date>,
    /// The sealed bottle they've had the longest. One without a purchase date comes last: nobody knows how long.
    pub next_to_open: Option<u64>,
    /// The bottle that has been open the longest.
    pub next_to_finish: Option<u64>,
}

impl ShelfLine {
    /// No finished bottles, and no bottle's id.
    pub(super) fn keep_to_what_friends_see(&mut self) {
        self.finished = 0;
        self.last_finished_on = None;
        self.next_to_open = None;
        self.next_to_finish = None;
    }
}

/// By product id, for those of `product_ids` that are on the person's shelf.
pub async fn shelf_lines(user: &User, product_ids: &[u64]) -> laravel::Result<HashMap<u64, ShelfLine>> {
    lines_of(user.id, product_ids).await
}

/// The database counts, so it doesn't matter how many bottles there are.
pub(super) async fn lines_of(user_id: u64, product_ids: &[u64]) -> laravel::Result<HashMap<u64, ShelfLine>> {
    if product_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let lines = db::query!(
        "select entries.product_id, entries.state,
            count(*) filter (where bottles.status = 'sealed') as sealed,
            count(*) filter (where bottles.status = 'open') as open,
            count(*) filter (where bottles.status = 'finished') as finished,
            max(bottles.finished_on) filter (where bottles.status = 'finished') as last_finished_on,
            (array_agg(bottles.id order by bottles.purchase_date nulls last, bottles.id)
                filter (where bottles.status = 'sealed'))[1] as next_to_open,
            (array_agg(bottles.id order by bottles.opened_on, bottles.id)
                filter (where bottles.status = 'open'))[1] as next_to_finish
        from shelf_entries as entries
        left join bottles on bottles.user_id = entries.user_id and bottles.product_id = entries.product_id
        where entries.user_id = {user_id} and entries.product_id in ({...product_ids})
        group by entries.id"
    )
    .select_as::<ShelfLine>()
    .await?;
    Ok(lines.into_iter().map(|line| (line.product_id, line)).collect())
}

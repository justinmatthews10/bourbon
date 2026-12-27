use std::collections::HashMap;

use laravel::db;
use serde::Serialize;

use crate::models::{ShelfState, User};
use crate::photos;

/// What lists of bourbons say about one that's on the person's shelf.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, db::FromRow)]
pub struct ShelfLine {
    #[serde(skip)]
    pub product_id: u64,
    pub state: ShelfState,
    pub sealed: i64,
    pub open: i64,
    pub finished: i64,
    /// The sealed bottle they've had the longest. One without a purchase date comes last: nobody knows how long.
    pub next_to_open: Option<u64>,
    /// The bottle that has been open the longest.
    pub next_to_finish: Option<u64>,
    /// A link to their own photo of one of these bottles. Only for their stash: the catalog has its own pictures.
    pub my_photo_url: Option<String>,
}

/// By product id, for those of `product_ids` that are on the person's shelf. The database counts, so it doesn't matter
/// how many bottles there are.
pub async fn shelf_lines(user: &User, product_ids: &[u64]) -> laravel::Result<HashMap<u64, ShelfLine>> {
    if product_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let user_id = user.id;
    let lines = db::query!(
        "select entries.product_id, entries.state,
            count(*) filter (where bottles.status = 'sealed') as sealed,
            count(*) filter (where bottles.status = 'open') as open,
            count(*) filter (where bottles.status = 'finished') as finished,
            (array_agg(bottles.id order by bottles.purchase_date nulls last, bottles.id)
                filter (where bottles.status = 'sealed'))[1] as next_to_open,
            (array_agg(bottles.id order by bottles.opened_on, bottles.id)
                filter (where bottles.status = 'open'))[1] as next_to_finish,
            null::text as my_photo_url
        from shelf_entries as entries
        left join bottles on bottles.user_id = entries.user_id and bottles.product_id = entries.product_id
        where entries.user_id = {user_id} and entries.product_id in ({...product_ids})
        group by entries.id"
    )
    .select_as::<ShelfLine>()
    .await?;
    let mut photos = photos::of_bourbons(user, product_ids).await?;
    let with_photo = |mut line: ShelfLine| {
        line.my_photo_url = photos.remove(&line.product_id);
        (line.product_id, line)
    };
    Ok(lines.into_iter().map(with_photo).collect())
}

use std::collections::HashMap;

use serde::Serialize;

use crate::models::{Bottle, BottleStatus, ShelfEntry, ShelfState, User};

/// What lists of bourbons say about one that's on the person's shelf.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ShelfLine {
    pub state: ShelfState,
    pub sealed: usize,
    pub open: usize,
    pub finished: usize,
    /// The sealed bottle they've had the longest.
    pub next_to_open: Option<u64>,
    /// The bottle that has been open the longest.
    pub next_to_finish: Option<u64>,
}

impl ShelfLine {
    fn new(state: ShelfState, bottles: &[&Bottle]) -> Self {
        let with = |status| bottles.iter().filter(move |bottle| bottle.status == status);
        // A bottle without a purchase date comes last: nobody knows how long they've had it.
        let first_bought = |bottle: &&&Bottle| (bottle.purchase_date.is_none(), bottle.purchase_date, bottle.id);

        Self {
            state,
            sealed: with(BottleStatus::Sealed).count(),
            open: with(BottleStatus::Open).count(),
            finished: with(BottleStatus::Finished).count(),
            next_to_open: with(BottleStatus::Sealed)
                .min_by_key(first_bought)
                .map(|bottle| bottle.id),
            next_to_finish: with(BottleStatus::Open)
                .min_by_key(|bottle| (bottle.opened_on, bottle.id))
                .map(|bottle| bottle.id),
        }
    }
}

/// By product id, for those of `product_ids` that are on the person's shelf.
pub async fn shelf_lines(user: &User, product_ids: &[u64]) -> laravel::Result<HashMap<u64, ShelfLine>> {
    let ids = || product_ids.iter().copied();
    let entries = user.shelf_entries().filter(ShelfEntry::product_id.is_in(ids()));
    let entries = entries.get().await?;
    let bottles = user.bottles().filter(Bottle::product_id.is_in(ids())).get().await?;

    let mut by_product: HashMap<u64, Vec<&Bottle>> = HashMap::new();
    for bottle in &bottles {
        by_product.entry(bottle.product_id).or_default().push(bottle);
    }
    let line = |entry: &ShelfEntry| {
        let bottles = by_product.get(&entry.product_id).map_or(&[][..], Vec::as_slice);
        ShelfLine::new(entry.state, bottles)
    };
    Ok(entries.iter().map(|entry| (entry.product_id, line(entry))).collect())
}

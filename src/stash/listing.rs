//! Which bourbons the stash page lists, and in what order: one of its tabs, or a search of the whole shelf.

use laravel::db::{self, Builder, Condition};

use crate::catalog::search_text;
use crate::models::{BottleStatus, Product, ShelfState, User};

/// What the page's address asks for. Anything in it that makes no sense is left out.
#[laravel::query]
pub struct Asked {
    #[default = ShelfState::Owned]
    pub tab: ShelfState,
    #[default]
    q: String,
}

impl Asked {
    /// What to search for. Empty shows the tab instead.
    pub fn search(&self) -> String {
        search_text::clean(&self.q)
    }
}

/// A search covers the whole shelf, whatever tab is open, and puts the best matches first.
pub fn bourbons(user: &User, asked: &Asked) -> Builder<Product> {
    let q = asked.search();
    if q.is_empty() {
        return Product::query()
            .filter(is_on_shelf(user, asked.tab))
            .order_by(Product::name)
            .order_by(Product::id);
    }

    let found = if means_finished(&q) {
        Product::has_words(&q) | has_bottle(user, BottleStatus::Finished)
    } else {
        Product::has_words(&q)
    };
    let user_id = user.id;
    Product::query()
        .filter(db::raw!(
            "products.id in (select product_id from shelf_entries where user_id = {user_id})"
        ))
        .filter(found)
        .scope(|query| Product::best_match_first(query, &q))
}

fn is_on_shelf(user: &User, state: ShelfState) -> Condition {
    let user_id = user.id;
    db::raw!("products.id in (select product_id from shelf_entries where user_id = {user_id} and state = {state})")
        .into()
}

fn has_bottle(user: &User, status: BottleStatus) -> Condition {
    let user_id = user.id;
    db::raw!("products.id in (select product_id from bottles where user_id = {user_id} and status = {status})").into()
}

/// Collectors say "killed". Only as the whole search: with more words it's part of a name.
fn means_finished(q: &str) -> bool {
    ["killed", "finished"].iter().any(|word| q.eq_ignore_ascii_case(word))
}

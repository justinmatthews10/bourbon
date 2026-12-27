//! Which bourbons the stash page lists, and in what order: one of its tabs, or a search of the whole shelf.

use laravel::db::{self, Builder, Condition};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::catalog::search_text;
use crate::models::{BottleStatus, Product, ShelfState, Style, User};

/// At least this many stars, going by the latest rating.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum RatingChoice {
    #[serde(rename = "none")]
    Unrated,
    #[serde(rename = "1")]
    One,
    #[serde(rename = "2")]
    Two,
    #[serde(rename = "3")]
    Three,
    #[serde(rename = "4")]
    Four,
    #[serde(rename = "5")]
    Five,
}

/// What the page's address asks for. Anything in it that makes no sense is left out.
#[laravel::query]
pub struct Asked {
    #[default = ShelfState::Owned]
    pub tab: ShelfState,
    /// Searches the whole shelf. Empty shows the tab instead.
    #[default]
    pub q: String,
    state: Option<ShelfState>,
    status: Option<BottleStatus>,
    style: Option<Style>,
    distillery: Option<String>,
    rating: Option<RatingChoice>,
}

/// What narrows the list down, as the page shows it.
#[derive(Clone, Debug, Serialize)]
pub struct Filters {
    /// Only while searching. Otherwise it's the tab.
    state: Option<ShelfState>,
    /// At least one of its bottles is.
    status: Option<BottleStatus>,
    style: Option<Style>,
    distillery: Option<String>,
    rating: Option<RatingChoice>,
}

impl Asked {
    /// Read it only after this.
    pub fn tidied(mut self) -> Self {
        self.q = search_text::clean(&self.q);
        self
    }

    pub fn filters(&self) -> Filters {
        // Postgres refuses the NUL character.
        let distillery = self
            .distillery
            .as_deref()
            .map(|name| name.replace(char::is_control, " "));
        Filters {
            state: self.state.filter(|_| !self.q.is_empty()),
            status: self.status,
            style: self.style,
            distillery: distillery
                .map(|name| name.trim().to_owned())
                .filter(|name| !name.is_empty()),
            rating: self.rating,
        }
    }
}

/// A search covers the whole shelf, whatever tab is open, and puts the best matches first.
pub fn bourbons(user: &User, asked: &Asked) -> Builder<Product> {
    let filters = asked.filters();
    let q = &asked.q;
    let mine = Product::query().scope(|query| narrowed(query, user, &filters));
    if q.is_empty() {
        return mine
            .filter(is_on_shelf(user, Some(asked.tab)))
            .order_by(Product::name)
            .order_by(Product::id);
    }

    let found = if means_finished(q) {
        Product::has_words(q) | has_bottle(user, BottleStatus::Finished)
    } else {
        Product::has_words(q)
    };
    mine.filter(is_on_shelf(user, filters.state))
        .filter(found)
        .scope(|query| Product::best_match_first(query, q))
}

fn narrowed(query: Builder<Product>, user: &User, filters: &Filters) -> Builder<Product> {
    query
        .when_some(filters.status, |query, status| query.filter(has_bottle(user, status)))
        .when_some(filters.style, |query, style| {
            query.filter(db::raw!("products.styles @> to_jsonb({style}::text)"))
        })
        .when_some(filters.distillery.clone(), |query, name| {
            query.filter(Product::distillery_name.eq(name))
        })
        .when_some(filters.rating, |query, rating| query.filter(has_rating(user, rating)))
}

/// `None` for any state.
fn is_on_shelf(user: &User, state: Option<ShelfState>) -> Condition {
    let user_id = user.id;
    match state {
        Some(state) => db::raw!(
            "products.id in (select product_id from shelf_entries where user_id = {user_id} and state = {state})"
        ),
        None => db::raw!("products.id in (select product_id from shelf_entries where user_id = {user_id})"),
    }
    .into()
}

fn has_rating(user: &User, rating: RatingChoice) -> Condition {
    let user_id = user.id;
    let least = match rating {
        RatingChoice::Unrated => {
            return db::raw!("products.id not in (select product_id from tastings where user_id = {user_id})").into();
        }
        RatingChoice::One => 1,
        RatingChoice::Two => 2,
        RatingChoice::Three => 3,
        RatingChoice::Four => 4,
        RatingChoice::Five => 5,
    };
    db::raw!(
        "(select stars from tastings where user_id = {user_id} and product_id = products.id
            order by tasted_on desc, id desc limit 1) >= {least}"
    )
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

/// What the filters offer: only what's somewhere on the person's shelf.
#[derive(Debug, Default, Serialize, db::FromRow)]
pub struct Choices {
    #[db(json)]
    statuses: Vec<BottleStatus>,
    #[db(json)]
    styles: Vec<Style>,
    #[db(json)]
    distilleries: Vec<String>,
    /// The highest of the latest ratings.
    best_rating: Option<String>,
    unrated: bool,
}

pub async fn choices(user: &User) -> laravel::Result<Choices> {
    let user_id = user.id;
    let choices = db::query!(
        "with mine as (
            select products.id, distillery_name, styles,
                (select stars from tastings where user_id = {user_id} and product_id = products.id
                    order by tasted_on desc, tastings.id desc limit 1) as rating
            from products
            where id in (select product_id from shelf_entries where user_id = {user_id})
        )
        select
            to_json(array(select distinct status from bottles where user_id = {user_id} order by 1)) as statuses,
            to_json(array(select distinct jsonb_array_elements_text(styles) from mine order by 1)) as styles,
            to_json(array(
                select distillery_name from mine group by distillery_name
                order by search_key(distillery_name), distillery_name
            )) as distilleries,
            (select trim_scale(max(rating))::text from mine) as best_rating,
            exists (select 1 from mine where rating is null) as unrated"
    )
    .select_one_as::<Choices>()
    .await?;
    Ok(choices.unwrap_or_default())
}

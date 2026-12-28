//! Which bourbons the stash page lists, and in what order: one of its tabs, or a search of the whole shelf.

use laravel::db::{self, Builder, Condition, Raw, col};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::catalog::search_text;
use crate::models::{Availability, BottleStatus, Product, ShelfSort, ShelfState, Style, User};
use crate::stash::tastings;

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
#[derive(Serialize)]
pub struct Asked {
    #[default = ShelfState::Owned]
    #[serde(skip_serializing_if = "is_first_tab")]
    pub tab: ShelfState,
    /// Searches the whole shelf. Empty shows the tab instead.
    #[default]
    #[serde(skip_serializing_if = "String::is_empty")]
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
        self.state = self.state.filter(|_| !self.q.is_empty());
        // Postgres refuses the NUL character.
        self.distillery = self
            .distillery
            .map(|name| name.replace(char::is_control, " ").trim().to_owned())
            .filter(|name| !name.is_empty());
        self
    }

    pub fn filters(&self) -> Filters {
        Filters {
            state: self.state,
            status: self.status,
            style: self.style,
            distillery: self.distillery.clone(),
            rating: self.rating,
        }
    }
}

// Serde decides how this is called. See "Phase 4" in docs/tech/followups.md.
#[allow(clippy::trivially_copy_pass_by_ref, reason = "serde passes a reference")]
fn is_first_tab(tab: &ShelfState) -> bool {
    *tab == ShelfState::Owned
}

/// Whose shelf is listed, in which order, and what of it whoever looks may see and ask about.
#[derive(Clone, Debug)]
pub struct Shelf {
    owner_id: u64,
    /// The choice of whoever looks.
    sort: ShelfSort,
    /// Every other one is as good as not on the shelf.
    states: Vec<ShelfState>,
}

impl Shelf {
    /// The person's own, with everything on it.
    pub fn own(user: &User) -> Self {
        Self {
            owner_id: user.id,
            sort: user.shelf_sort,
            states: vec![ShelfState::Owned, ShelfState::Tasted, ShelfState::Wishlist],
        }
    }

    pub fn sort(&self) -> ShelfSort {
        self.sort
    }

    /// A search covers the whole shelf, whatever tab is open, and puts the best matches first.
    pub fn bourbons(&self, asked: &Asked) -> Builder<Product> {
        let filters = asked.filters();
        let q = &asked.q;
        let listed = Product::query().scope(|query| self.narrowed(query, &filters));
        if q.is_empty() {
            return listed
                .filter(self.holds(Some(asked.tab)))
                .scope(|query| self.sorted(query));
        }

        let found = if means_finished(q) {
            Product::has_words(q) | self.has_bottle(BottleStatus::Finished)
        } else {
            Product::has_words(q)
        };
        listed
            .filter(self.holds(filters.state))
            .filter(found)
            .scope(|query| Product::best_match_first(query, q))
    }

    fn narrowed(&self, query: Builder<Product>, filters: &Filters) -> Builder<Product> {
        query
            .when_some(filters.status, |query, status| query.filter(self.has_bottle(status)))
            .when_some(filters.style, |query, style| {
                query.filter(db::raw!("products.styles @> to_jsonb({style}::text)"))
            })
            .when_some(filters.distillery.clone(), |query, name| {
                query.filter(Product::distillery_name.eq(name))
            })
            .when_some(filters.rating, |query, rating| query.filter(self.has_rating(rating)))
    }

    /// Equal ones go by name, and so do those the order says nothing about, at the end.
    fn sorted(&self, query: Builder<Product>) -> Builder<Product> {
        let owner_id = self.owner_id;
        let query = match self.sort {
            ShelfSort::Name => query,
            // A new bottle of a bourbon that was there already counts too. What the purchase date says doesn't.
            ShelfSort::RecentlyAdded => query.order_by(
                db::raw!(
                    "greatest(
                        (select created_at from shelf_entries where user_id = {owner_id} and product_id = products.id),
                        (select max(created_at) from bottles where user_id = {owner_id} and product_id = products.id))"
                )
                .desc(),
            ),
            ShelfSort::MyRating => query
                .order_by(self.is_unrated())
                .order_by(tastings::latest_stars(owner_id).desc()),
            ShelfSort::Rarity => query.in_order_of(
                Product::availability,
                [
                    Availability::Discontinued,
                    Availability::Allocated,
                    Availability::Limited,
                    Availability::Wide,
                    Availability::Everyday,
                ],
            ),
            ShelfSort::Proof => query.order_by(Product::proof.desc()),
            ShelfSort::OpenFirst => query
                .order_by(self.has_bottle(BottleStatus::Open).desc())
                .order_by(self.has_bottle(BottleStatus::Sealed).desc()),
        };
        // The search key doesn't mind capitals and apostrophes.
        query.order_by(db::raw!("products.name_key")).order_by(Product::id)
    }

    /// Whether a bourbon is on the shelf in this state. `None` for any state.
    fn holds(&self, state: Option<ShelfState>) -> Condition {
        let owner_id = self.owner_id;
        let states = self
            .states
            .iter()
            .filter(|on_show| state.is_none_or(|state| state == **on_show));
        db::any(states.map(|state| {
            Condition::from(db::raw!(
                "products.id in (select product_id from shelf_entries where user_id = {owner_id} and state = {state})"
            ))
        }))
    }

    fn is_unrated(&self) -> Raw {
        let owner_id = self.owner_id;
        db::raw!("products.id not in (select product_id from tastings where user_id = {owner_id})")
    }

    fn has_rating(&self, rating: RatingChoice) -> Condition {
        let least = match rating {
            RatingChoice::Unrated => return self.is_unrated().into(),
            RatingChoice::One => 1,
            RatingChoice::Two => 2,
            RatingChoice::Three => 3,
            RatingChoice::Four => 4,
            RatingChoice::Five => 5,
        };
        db::expr(tastings::latest_stars(self.owner_id)).ge(least)
    }

    fn has_bottle(&self, status: BottleStatus) -> Raw {
        let owner_id = self.owner_id;
        db::raw!("products.id in (select product_id from bottles where user_id = {owner_id} and status = {status})")
    }

    /// How many are in each state. One without any is left out.
    pub async fn totals(&self) -> laravel::Result<Vec<(ShelfState, i64)>> {
        db::table("shelf_entries")
            .filter(col("user_id").eq(self.owner_id) & col("state").is_in(&self.states))
            .select(("state", col("*").count()))
            .group_by(["state"])
            .get()
            .await
    }

    pub async fn choices(&self) -> laravel::Result<Choices> {
        let latest = db::table("products")
            .filter(self.holds(None))
            .select([tastings::latest_stars(self.owner_id).alias("stars")]);
        let best: Option<Decimal> = db::table(db::sub(latest, "latest")).max("stars").await?;
        let best = best.map(|stars| stars.normalized().to_string());
        let (owner_id, states) = (self.owner_id, &self.states);
        let choices = db::query!(
            "with listed as (
                select id, distillery_name, styles from products
                where id in (select product_id from shelf_entries where user_id = {owner_id} and state in ({...states}))
            )
            select
                to_json(array(select distinct status from bottles where user_id = {owner_id} order by 1)) as statuses,
                to_json(array(select distinct jsonb_array_elements_text(styles) from listed order by 1)) as styles,
                to_json(array(
                    select distillery_name from listed group by distillery_name
                    order by search_key(distillery_name), distillery_name
                )) as distilleries,
                {best}::text as best_rating,
                exists (select 1 from listed where id not in (
                    select product_id from tastings where user_id = {owner_id}
                )) as unrated"
        )
        .select_one_as::<Choices>()
        .await?;
        Ok(choices.unwrap_or_default())
    }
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

//! Which bourbons the stash page lists, and in what order: one of its tabs, or a search of the whole shelf.

use std::collections::HashMap;

use laravel::db::{self, Builder, Condition, Raw};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::catalog::search_text;
use crate::friends::Friend;
use crate::models::{BottleStatus, Product, ProductStatus, ShelfSort, ShelfState, Style, User};
use crate::stash::lines::{ShelfLine, lines_of};
use crate::stash::stoppers::{self, Stopper};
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

/// A tab of the stash page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Tab {
    Owned,
    /// Every bourbon with a finished bottle, also one that's still Owned or on the wishlist. Only on one's own shelf.
    Finished,
    /// On one's own shelf without those under Finished. Friends see them here: to them it's just Tasted.
    Tasted,
    Wishlist,
}

impl From<ShelfState> for Tab {
    fn from(state: ShelfState) -> Self {
        match state {
            ShelfState::Owned => Self::Owned,
            ShelfState::Tasted => Self::Tasted,
            ShelfState::Wishlist => Self::Wishlist,
        }
    }
}

/// What the page's address asks for. Anything in it that makes no sense is left out.
#[laravel::query]
#[derive(Serialize)]
pub struct Asked {
    #[default = Tab::Owned]
    #[serde(skip_serializing_if = "is_first_tab")]
    pub tab: Tab,
    /// Searches the whole shelf. Empty shows the tab instead.
    #[default]
    #[serde(skip_serializing_if = "String::is_empty")]
    pub q: String,
    state: Option<Tab>,
    status: Option<BottleStatus>,
    style: Option<Style>,
    distillery: Option<String>,
    rating: Option<RatingChoice>,
}

/// What narrows the list down, as the page shows it.
#[derive(Clone, Debug, Serialize)]
pub struct Filters {
    /// Only while searching. Otherwise it's the tab.
    state: Option<Tab>,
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

    /// The one that's listed. `None` for a search of all of them.
    pub fn only_tab(&self) -> Option<Tab> {
        if self.q.is_empty() { Some(self.tab) } else { self.state }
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
fn is_first_tab(tab: &Tab) -> bool {
    *tab == Tab::Owned
}

/// Whose shelf is listed, in which order, and what of it whoever looks may see and ask about.
#[derive(Clone, Debug)]
pub struct Shelf {
    owner_id: u64,
    /// The choice of whoever looks.
    sort: ShelfSort,
    /// Every other one is as good as not on the shelf.
    states: Vec<ShelfState>,
    /// Friends never see a finished bottle or a bourbon that isn't approved, nor anything that hints at one.
    is_a_friends: bool,
    /// Ratings and bottles are part of the stash. Without it there's nothing to see, filter or sort by.
    shows_stash: bool,
}

impl Shelf {
    /// The person's own, with everything on it.
    pub fn own(user: &User) -> Self {
        Self {
            owner_id: user.id,
            sort: user.shelf_sort,
            states: vec![ShelfState::Owned, ShelfState::Tasted, ShelfState::Wishlist],
            is_a_friends: false,
            shows_stash: true,
        }
    }

    /// As far as they share it, in the order `viewer` chose. By name if that order would say something they don't share.
    pub fn of_friend(friend: &Friend, viewer: &User) -> Self {
        let shows_stash = friend.shares_stash();
        let states = [
            (ShelfState::Owned, shows_stash),
            (ShelfState::Tasted, shows_stash),
            (ShelfState::Wishlist, friend.shares_wishlist()),
        ];
        let sort = match viewer.shelf_sort {
            ShelfSort::MyRating | ShelfSort::OpenFirst if !shows_stash => ShelfSort::Name,
            sort => sort,
        };
        Self {
            owner_id: friend.id(),
            sort,
            states: states
                .into_iter()
                .filter(|(_, on)| *on)
                .map(|(state, _)| state)
                .collect(),
            is_a_friends: true,
            shows_stash,
        }
    }

    /// Leaves out what whoever looks may not ask, so an address typed by hand tells no more than the page. Tidies too.
    pub fn allowed(&self, asked: Asked) -> Asked {
        let mut asked = asked.tidied();
        if !self.has_tab(asked.tab) {
            asked.tab = self.states.first().copied().map_or(Tab::Owned, Tab::from);
        }
        asked.state = asked.state.filter(|tab| self.has_tab(*tab));
        asked.status = asked
            .status
            .filter(|status| self.shows_stash && !(self.is_a_friends && *status == BottleStatus::Finished));
        asked.rating = asked.rating.filter(|_| self.shows_stash);
        asked
    }

    fn has_tab(&self, tab: Tab) -> bool {
        match tab {
            Tab::Finished => !self.is_a_friends,
            _ => self.states.iter().any(|state| Tab::from(*state) == tab),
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
                .filter(self.lists(Some(asked.tab)))
                .scope(|query| self.sorted(query, asked.tab));
        }

        let found = if !self.is_a_friends && means_finished(q) {
            Product::has_words(q) | self.has_bottle(BottleStatus::Finished)
        } else {
            Product::has_words(q)
        };
        listed
            .filter(self.lists(filters.state))
            .filter(found)
            .scope(|query| Product::best_match_first(query, q))
    }

    fn narrowed(&self, query: Builder<Product>, filters: &Filters) -> Builder<Product> {
        query
            .when_some(filters.status, |query, status| query.filter(self.has_bottle(status)))
            .when_some(filters.style, |query, style| query.filter(Product::has_style(style)))
            .when_some(filters.distillery.clone(), |query, name| {
                query.filter(Product::distillery_name.eq(name))
            })
            .when_some(filters.rating, |query, rating| query.filter(self.has_rating(rating)))
    }

    /// Equal ones go by name, and so do those the order says nothing about, at the end.
    fn sorted(&self, query: Builder<Product>, tab: Tab) -> Builder<Product> {
        let (owner_id, counts_finished) = (self.owner_id, !self.is_a_friends);
        let query = match self.sort {
            ShelfSort::Name => query,
            // There, what happened last is that a bottle was finished.
            ShelfSort::RecentlyAdded if tab == Tab::Finished => query.order_by(
                db::raw!(
                    "(select max(finished_on) from bottles where user_id = {owner_id} and product_id = products.id)"
                )
                .desc(),
            ),
            // A new bottle of a bourbon that was there already counts too. What the purchase date says doesn't.
            ShelfSort::RecentlyAdded => query.order_by(
                db::raw!(
                    "greatest(
                        (select created_at from shelf_entries where user_id = {owner_id} and product_id = products.id),
                        (select max(created_at) from bottles 
                            where user_id = {owner_id} and product_id = products.id
                                and ({counts_finished}::bool or status <> 'finished')))"
                )
                .desc(),
            ),
            ShelfSort::MyRating => query
                .order_by(self.is_unrated())
                .order_by(tastings::latest_stars(owner_id).desc()),
            ShelfSort::Rarity => Product::rarest_first(query),
            ShelfSort::Proof => query.order_by(Product::proof.desc()),
            ShelfSort::OpenFirst => query
                .order_by(self.has_bottle(BottleStatus::Open).desc())
                .order_by(self.has_bottle(BottleStatus::Sealed).desc()),
        };
        // The search key doesn't mind capitals and apostrophes.
        query.order_by(db::raw!("products.name_key")).order_by(Product::id)
    }

    /// Whether a bourbon is under this tab. `None` for any tab.
    fn lists(&self, tab: Option<Tab>) -> Condition {
        let has_finished = || Condition::from(self.has_bottle(BottleStatus::Finished));
        match tab {
            None => self.holds(None),
            Some(Tab::Owned) => self.holds(Some(ShelfState::Owned)),
            Some(Tab::Finished) => self.holds(None) & has_finished(),
            Some(Tab::Tasted) if self.is_a_friends => self.holds(Some(ShelfState::Tasted)),
            Some(Tab::Tasted) => self.holds(Some(ShelfState::Tasted)) & !has_finished(),
            Some(Tab::Wishlist) => self.holds(Some(ShelfState::Wishlist)),
        }
    }

    /// Whether a bourbon is on the shelf in this state. `None` for any state.
    pub fn holds(&self, state: Option<ShelfState>) -> Condition {
        let owner_id = self.owner_id;
        let may_be_shown = if self.is_a_friends {
            Product::status.eq(ProductStatus::Approved)
        } else {
            db::all(Vec::<Condition>::new())
        };
        let states = self
            .states
            .iter()
            .filter(|on_show| state.is_none_or(|state| state == **on_show));
        let in_state = states.map(|state| {
            Condition::from(db::raw!(
                "products.id in (select product_id from shelf_entries where user_id = {owner_id} and state = {state})"
            ))
        });
        may_be_shown & db::any(in_state)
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

    /// Their latest rating of each of these bourbons they rated, by bourbon id.
    pub async fn latest_ratings(&self, product_ids: &[u64]) -> laravel::Result<HashMap<u64, String>> {
        if !self.shows_stash {
            return Ok(HashMap::new());
        }
        let ratings: Vec<(u64, Option<Decimal>)> = db::table("products")
            .filter(Product::id.is_in(product_ids))
            .select((Product::id, tastings::latest_stars(self.owner_id).alias("stars")))
            .get()
            .await?;
        Ok(ratings
            .into_iter()
            .filter_map(|(id, stars)| Some((id, stars?.normalized().to_string())))
            .collect())
    }

    /// By bourbon id. Like the ratings, it takes bourbons that `bourbons` found.
    pub async fn lines(&self, product_ids: &[u64]) -> laravel::Result<HashMap<u64, ShelfLine>> {
        let mut lines = lines_of(self.owner_id, product_ids).await?;
        if self.is_a_friends {
            lines.values_mut().for_each(ShelfLine::keep_to_what_friends_see);
        }
        Ok(lines)
    }

    /// The letters of their Blanton's stoppers. `None` if whoever looks may not see bottles.
    pub async fn stoppers(&self) -> laravel::Result<Option<Vec<Stopper>>> {
        if !self.shows_stash {
            return Ok(None);
        }
        stoppers::found(self.owner_id, None, !self.is_a_friends).await.map(Some)
    }

    /// How many are under each tab.
    pub async fn totals(&self) -> laravel::Result<Totals> {
        if self.states.is_empty() {
            return Ok(Totals::default());
        }
        let (owner_id, states, shows_all) = (self.owner_id, &self.states, !self.is_a_friends);
        let totals = db::query!(
            "with listed as (
                select state, {shows_all}::bool and exists (
                    select 1 from bottles
                    where user_id = {owner_id} and product_id = entries.product_id and status = 'finished'
                ) as has_finished
                from shelf_entries entries
                where user_id = {owner_id} and state in ({...states})
                    and ({shows_all}::bool or product_id in (select id from products where status = 'approved'))
            )
            select
                count(*) filter (where state = 'owned') as owned,
                count(*) filter (where has_finished) as finished,
                count(*) filter (where state = 'tasted' and not has_finished) as tasted,
                count(*) filter (where state = 'wishlist') as wishlist
            from listed"
        )
        .select_one_as::<Totals>()
        .await?;
        Ok(totals.unwrap_or_default())
    }

    pub async fn choices(&self) -> laravel::Result<Choices> {
        if self.states.is_empty() {
            return Ok(Choices::default());
        }
        let latest = db::table("products")
            .filter(self.holds(None))
            .select([tastings::latest_stars(self.owner_id).alias("stars")]);
        let best: Option<Decimal> = db::table(db::sub(latest, "latest")).max("stars").await?;
        let best = best.map(|stars| stars.normalized().to_string());
        let (owner_id, states, shows_all) = (self.owner_id, &self.states, !self.is_a_friends);
        let choices = db::query!(
            "with listed as (
                select id, distillery_name, styles from products
                where id in (select product_id from shelf_entries where user_id = {owner_id} and state in ({...states}))
                    and ({shows_all}::bool or status = 'approved')
            )
            select
                to_json(array(
                    select distinct status from bottles
                    where user_id = {owner_id} and product_id in (select id from listed)
                        and ({shows_all}::bool or status <> 'finished')
                    order by 1
                )) as statuses,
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
        let mut choices = choices.unwrap_or_default();
        if !self.shows_stash {
            choices.hide_the_stash();
        }
        Ok(choices)
    }
}

/// Collectors say "killed". Only as the whole search: with more words it's part of a name.
fn means_finished(q: &str) -> bool {
    ["killed", "finished"].iter().any(|word| q.eq_ignore_ascii_case(word))
}

/// The numbers on the tabs. A bourbon counts under each tab that lists it.
#[derive(Debug, Default, Serialize, db::FromRow)]
pub struct Totals {
    pub owned: i64,
    /// Always 0 on a friend's shelf.
    pub finished: i64,
    pub tasted: i64,
    pub wishlist: i64,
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

impl Choices {
    fn hide_the_stash(&mut self) {
        self.statuses.clear();
        self.best_rating = None;
        self.unrated = false;
    }
}

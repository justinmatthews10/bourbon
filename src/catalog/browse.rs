//! Which whiskeys the catalog page lists, and in what order.

use laravel::db::{self, Builder, Condition};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::catalog::search_text;
use crate::models::{Availability, PriceRange, Product, ShelfState, Style, User};

/// What a whiskey is, whatever else its label says. Each one is of one kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Bourbon,
    Rye,
    Tennessee,
    OtherAmerican,
    Scotch,
    Irish,
    Canadian,
    Japanese,
    Elsewhere,
}

impl Kind {
    /// The styles that say so. A bourbon is what has none of the others'.
    fn styles(self) -> &'static [Style] {
        match self {
            Self::Bourbon => &[],
            Self::Rye => &[Style::RyeWhiskey, Style::StraightRye],
            Self::Tennessee => &[Style::Tennessee],
            Self::OtherAmerican => &[Style::WheatWhiskey, Style::AmericanSingleMalt, Style::AmericanWhiskey],
            Self::Scotch => &[Style::ScotchSingleMalt, Style::ScotchBlended],
            Self::Irish => &[Style::Irish],
            Self::Canadian => &[Style::Canadian],
            Self::Japanese => &[Style::Japanese],
            Self::Elsewhere => &[Style::WorldWhisky],
        }
    }

    fn matches(self) -> Condition {
        if self == Self::Bourbon {
            let others = Style::VARIANTS.iter().filter(|style| style.is_other_whiskey());
            // A suggestion has no style until an admin sets it, so nobody knows yet what it is.
            return Condition::from(db::raw!("products.styles <> '[]'::jsonb"))
                & !db::any(others.map(|style| Product::has_style(*style)));
        }
        db::any(self.styles().iter().map(|style| Product::has_style(*style)))
    }
}

/// The same steps as the stats page. The last two of those are one here, because few whiskeys are over 130.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
enum ProofRange {
    #[serde(rename = "under_90")]
    Under90,
    #[serde(rename = "90")]
    From90,
    #[serde(rename = "100")]
    From100,
    #[serde(rename = "110")]
    From110,
    #[serde(rename = "120")]
    From120,
}

impl ProofRange {
    fn matches(self) -> Condition {
        let from = |proof: i64| Product::proof.ge(Decimal::from(proof));
        let under = |proof: i64| Product::proof.lt(Decimal::from(proof));
        match self {
            Self::Under90 => under(90),
            Self::From90 => from(90) & under(100),
            Self::From100 => from(100) & under(110),
            Self::From110 => from(110) & under(120),
            Self::From120 => from(120),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
enum OnShelf {
    Yes,
    No,
}

impl OnShelf {
    /// Owned, tasted or on the wishlist.
    fn matches(self, user: &User) -> Condition {
        let user_id = user.id;
        let on = Condition::from(db::raw!(
            "products.id in (select product_id from shelf_entries where user_id = {user_id})"
        ));
        match self {
            Self::Yes => on,
            Self::No => !on,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Sort {
    Name,
    Rarity,
    Proof,
    Age,
    Price,
}

/// What the page's address asks for. Anything in it that makes no sense is left out.
#[laravel::query]
#[derive(Serialize)]
pub struct Asked {
    #[default]
    #[serde(skip_serializing_if = "String::is_empty")]
    pub q: String,
    /// To rate one instead of adding one.
    #[default]
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub rate: bool,
    /// To add one as this, from the stash.
    pub add: Option<ShelfState>,
    kind: Option<Kind>,
    style: Option<Style>,
    rarity: Option<Availability>,
    price: Option<PriceRange>,
    proof: Option<ProofRange>,
    on_shelf: Option<OnShelf>,
    /// `None` is the best match first in a search, and by name without one.
    pub sort: Option<Sort>,
}

/// What narrows the list down, as the page shows it.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Filters {
    kind: Option<Kind>,
    style: Option<Style>,
    rarity: Option<Availability>,
    price: Option<PriceRange>,
    proof: Option<ProofRange>,
    on_shelf: Option<OnShelf>,
}

impl Asked {
    /// Read it only after this.
    pub fn tidied(mut self) -> Self {
        self.q = search_text::clean(&self.q);
        self
    }

    pub fn filters(&self) -> Filters {
        Filters {
            kind: self.kind,
            style: self.style,
            rarity: self.rarity,
            price: self.price,
            proof: self.proof,
            on_shelf: self.on_shelf,
        }
    }

    /// Only what `user` may see.
    pub fn whiskeys(&self, user: &User) -> Builder<Product> {
        let listed = Product::query()
            .filter(Product::visible_to(user))
            .scope(|query| self.narrowed(query, user));
        if self.q.is_empty() {
            return sorted(listed, self.sort.unwrap_or(Sort::Name));
        }
        match self.sort {
            None => Product::matching(listed, &self.q),
            Some(sort) => sorted(listed.filter(Product::has_words(&self.q)), sort),
        }
    }

    fn narrowed(&self, query: Builder<Product>, user: &User) -> Builder<Product> {
        query
            .when_some(self.kind, |query, kind| query.filter(kind.matches()))
            .when_some(self.style, |query, style| query.filter(Product::has_style(style)))
            .when_some(self.rarity, |query, rarity| {
                query.filter(Product::availability.eq(rarity))
            })
            .when_some(self.price, |query, price| query.filter(Product::price_range.eq(price)))
            .when_some(self.proof, |query, proof| query.filter(proof.matches()))
            .when_some(self.on_shelf, |query, on_shelf| query.filter(on_shelf.matches(user)))
    }
}

/// Equal ones go by name. What isn't known goes last.
fn sorted(query: Builder<Product>, sort: Sort) -> Builder<Product> {
    let query = match sort {
        Sort::Name => query,
        Sort::Rarity => Product::rarest_first(query),
        Sort::Proof => query.order_by(Product::proof.desc()),
        Sort::Age => query
            .order_by(db::raw!("products.age_years is null"))
            .order_by(Product::age_years.desc()),
        Sort::Price => query.in_order_of(
            Product::price_range,
            [PriceRange::One, PriceRange::Two, PriceRange::Three, PriceRange::Four],
        ),
    };
    query.order_by(Product::name).order_by(Product::id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn story_2_11_every_other_whiskey_is_of_one_kind() {
        for style in Style::VARIANTS {
            let kinds = Kind::VARIANTS
                .iter()
                .filter(|kind| kind.styles().contains(style))
                .count();
            assert_eq!(kinds, usize::from(style.is_other_whiskey()), "{style:?}");
        }
    }
}

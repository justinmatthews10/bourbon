use laravel::db::{self, Builder, Condition, Json};
use laravel::model::{BelongsTo, Faker, HasMany, HasOne, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::{Image, ProductAlias, Release, Submission, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    Bourbon,
    StraightBourbon,
    BottledInBond,
    Wheated,
    HighRye,
    SmallBatch,
    SingleBarrel,
    CaskStrength,
    RyeWhiskey,
    StraightRye,
    Tennessee,
    WheatWhiskey,
    AmericanSingleMalt,
    AmericanWhiskey,
    ScotchSingleMalt,
    ScotchBlended,
    Irish,
    Canadian,
    Japanese,
    WorldWhisky,
}

impl Style {
    /// Whether it says what the whiskey is, and that isn't a bourbon.
    pub fn is_other_whiskey(self) -> bool {
        matches!(
            self,
            Self::RyeWhiskey
                | Self::StraightRye
                | Self::Tennessee
                | Self::WheatWhiskey
                | Self::AmericanSingleMalt
                | Self::AmericanWhiskey
                | Self::ScotchSingleMalt
                | Self::ScotchBlended
                | Self::Irish
                | Self::Canadian
                | Self::Japanese
                | Self::WorldWhisky
        )
    }
}

/// Roughly what it costs in a store. Never the source of its rarity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum PriceRange {
    #[serde(rename = "$")]
    One,
    #[serde(rename = "$$")]
    Two,
    #[serde(rename = "$$$")]
    Three,
    #[serde(rename = "$$$$")]
    Four,
}

/// How hard it is to find. The app shows it as rarity, Common to Legendary, in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Availability {
    Everyday,
    Wide,
    Limited,
    Allocated,
    /// The top step, Legendary. Also for bourbons still made that almost nobody finds, so never show this name.
    Discontinued,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ProductStatus {
    Draft,
    Approved,
    Rejected,
    Merged,
}

/// A bourbon in the shared catalog.
#[model]
pub struct Product {
    pub id: u64,
    pub name: String,
    pub brand: String,
    pub distillery_name: String,
    #[default]
    pub styles: Json<Vec<Style>>,
    pub proof: Decimal,
    /// `None` means no age statement.
    pub age_years: Option<i16>,
    /// The four grains are all set, or all `None` when the mashbill is undisclosed.
    pub corn_percent: Option<i16>,
    pub rye_percent: Option<i16>,
    pub wheat_percent: Option<i16>,
    pub barley_percent: Option<i16>,
    pub price_range: Option<PriceRange>,
    /// An estimate for a 750 ml bottle. `None` means not known, and it's never 0.
    pub store_price: Option<Decimal>,
    /// The day the price is from.
    pub store_price_on: Option<Date>,
    /// When an admin last changed the price. `catalog:prices` then leaves it alone.
    pub store_price_edited_at: Option<Timestamp>,
    /// Set by the admin on approval.
    pub availability: Option<Availability>,
    pub description: Option<String>,
    #[default]
    pub status: ProductStatus,
    /// The product that was kept, once this one is merged.
    pub merged_into_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub merged_into: BelongsTo<Option<Product>>,
    #[has_many]
    pub aliases: HasMany<ProductAlias>,
    #[has_many]
    pub releases: HasMany<Release>,
    #[has_one]
    pub image: HasOne<Option<Image>>,
    #[has_one]
    pub submission: HasOne<Option<Submission>>,
}

impl Product {
    /// Approved bourbons, plus the person's own suggestions, whether they wait for review or were turned down.
    pub fn visible_to(user: &User) -> Condition {
        Product::status.eq(ProductStatus::Approved)
            | (Product::status.is_in([ProductStatus::Draft, ProductStatus::Rejected])
                & Product::submission.exists_where(Submission::submitter_id.eq(user.id)))
    }

    /// In the order people see them.
    pub async fn load_releases(&mut self) -> laravel::Result<()> {
        let by_label = Product::releases.query(|releases| releases.order_by(Release::label).order_by(Release::id));
        self.load(by_label).await?;
        Ok(())
    }

    pub fn has_style(style: Style) -> Condition {
        db::raw!("products.styles @> to_jsonb({style}::text)").into()
    }

    /// From Legendary to Common, then the ones without a rarity.
    pub fn rarest_first(query: Builder<Product>) -> Builder<Product> {
        query.in_order_of(
            Product::availability,
            [
                Availability::Discontinued,
                Availability::Allocated,
                Availability::Limited,
                Availability::Wide,
                Availability::Everyday,
            ],
        )
    }

    /// Every word typed is in the name, brand, distillery or an alias.
    pub fn has_words(text: &str) -> Condition {
        db::all(text.split_whitespace().map(|word| {
            Condition::from(db::raw!(
                "products.search_text like '%' || search_key({word}::text) || '%' or exists (
                    select 1 from product_aliases
                    where product_id = products.id and name_key like '%' || search_key({word}::text) || '%'
                )"
            ))
        }))
    }

    /// Bourbons that match what was typed, best matches first. Chain it after `visible_to`.
    pub fn matching(query: Builder<Product>, text: &str) -> Builder<Product> {
        Self::best_match_first(query.filter(Self::has_words(text)), text)
    }

    /// The exact name, then names starting with the text, then the rest.
    pub fn best_match_first(query: Builder<Product>, text: &str) -> Builder<Product> {
        query
            .order_by(db::raw!(
                "case
                    when products.name_key = search_key({text}::text) or exists (
                        select 1 from product_aliases
                        where product_id = products.id and name_key = search_key({text}::text)
                    ) then 0
                    when products.name_key like search_key({text}::text) || '%'
                        or products.brand_key like search_key({text}::text) || '%'
                        or exists (
                            select 1 from product_aliases
                            where product_id = products.id and name_key like search_key({text}::text) || '%'
                        ) then 1
                    else 2
                end"
            ))
            .order_by(Product::name)
            .order_by(Product::id)
    }

    /// Bourbons already in the catalog, or waiting for review, that look like the same one.
    pub fn duplicates_of(brand: &str, name: &str, aliases: &[String]) -> Builder<Product> {
        let same_name = std::iter::once(name)
            .chain(aliases.iter().map(String::as_str))
            .map(|name| Condition::from(db::raw!("products.name_key = search_key({name}::text)")));
        let known_alias = db::raw!(
            "exists (
                select 1 from product_aliases
                where product_id = products.id and name_key = search_key({name}::text)
            )"
        );

        Product::query()
            .filter(Product::status.is_in([ProductStatus::Draft, ProductStatus::Approved]))
            .filter(db::raw!("products.brand_key = search_key({brand}::text)"))
            .filter(db::any(same_name) | known_alias)
            .order_by(Product::id)
    }
}

#[factory(Product)]
pub struct ProductFactory;

impl ProductFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Product> {
        create!(Product {
            name: format!("{} Reserve", fake.unique().last_name()),
            brand: fake.last_name(),
            distillery_name: format!("{} Distillery", fake.last_name()),
            styles: vec![Style::Bourbon],
            proof: Decimal::from(90),
            price_range: PriceRange::Two,
            description: fake.sentence(),
        })
    }

    pub fn approved(self) -> Self {
        self.state(|product, _| {
            product
                .status(ProductStatus::Approved)
                .availability(Availability::Everyday)
        })
    }
}

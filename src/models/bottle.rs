use laravel::db::Condition;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::{Product, Release, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum BottleStatus {
    Sealed,
    Open,
    Finished,
}

/// One physical bottle someone owns or owned. Change it through `stash`, which keeps the shelf entry right too.
#[model]
pub struct Bottle {
    pub id: u64,
    pub user_id: u64,
    pub product_id: u64,
    /// Always one of the product's own.
    pub release_id: Option<u64>,
    /// `None` means not known. A gift is 0.
    pub price: Option<Decimal>,
    pub store: Option<String>,
    pub purchase_date: Option<Date>,
    #[default]
    pub size_ml: i16,
    #[default]
    pub status: BottleStatus,
    /// Also empty for a finished bottle that was never opened, such as a gift.
    pub opened_on: Option<Date>,
    pub finished_on: Option<Date>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub product: BelongsTo<Product>,
    #[belongs_to]
    pub release: BelongsTo<Option<Release>>,
}

impl Bottle {
    /// Sealed or open: the ones that make a bourbon Owned.
    pub fn is_unfinished() -> Condition {
        Bottle::status.ne(BottleStatus::Finished)
    }
}

#[factory(Bottle)]
pub struct BottleFactory;

impl BottleFactory {
    /// The bottle alone, without the shelf entry `stash::bottles::add` makes.
    fn definition(_: &mut Faker) -> impl IntoCreate<Bottle> {
        create!(Bottle {
            user: User::factory(),
            product: Product::factory().approved(),
        })
    }
}

use laravel::db::Condition;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Availability, Bottle, Product, Tasting};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ReleaseKind {
    Batch,
    Year,
    /// A store or barrel pick.
    Pick,
}

/// One batch, year or barrel pick of a bourbon.
#[model]
pub struct Release {
    pub id: u64,
    pub product_id: u64,
    pub kind: ReleaseKind,
    pub label: String,
    /// `None` means the product's proof.
    pub proof: Option<Decimal>,
    /// `None` means the product's availability.
    pub availability: Option<Availability>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub product: BelongsTo<Product>,
    #[has_many]
    pub bottles: HasMany<Bottle>,
    #[has_many]
    pub tastings: HasMany<Tasting>,
}

impl Release {
    /// Someone's bottle or tasting points at it, so it can't be removed.
    pub fn is_in_use() -> Condition {
        Release::bottles.exists() | Release::tastings.exists()
    }
}

#[factory(Release)]
pub struct ReleaseFactory;

impl ReleaseFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Release> {
        create!(Release {
            product: Product::factory(),
            kind: ReleaseKind::Batch,
            label: format!("Batch {}", fake.unique().alphanumeric(6)),
        })
    }
}

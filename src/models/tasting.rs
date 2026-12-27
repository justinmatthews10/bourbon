use laravel::model::{BelongsTo, BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, date};

use crate::models::{FlavorTag, Product, Release, User};

/// One time someone rated a bourbon. The newest is their latest `tasted_on`, then the highest id.
#[model]
pub struct Tasting {
    pub id: u64,
    pub user_id: u64,
    pub product_id: u64,
    /// Always one of the product's own.
    pub release_id: Option<u64>,
    pub tasted_on: Date,
    /// 0.5 to 5, in halves.
    pub stars: Decimal,
    pub nose: Option<String>,
    pub palate: Option<String>,
    pub finish: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub product: BelongsTo<Product>,
    #[belongs_to]
    pub release: BelongsTo<Option<Release>>,
    #[belongs_to_many(table = "tasting_flavor_tags")]
    pub flavor_tags: BelongsToMany<FlavorTag>,
}

#[factory(Tasting)]
pub struct TastingFactory;

impl TastingFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<Tasting> {
        create!(Tasting {
            user: User::factory(),
            product: Product::factory().approved(),
            tasted_on: date(2026, 1, 15),
            stars: Decimal::from(4),
        })
    }
}

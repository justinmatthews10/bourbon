use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Product;

/// Another name people use for a bourbon, such as "Weller SR".
#[model]
pub struct ProductAlias {
    pub id: u64,
    pub product_id: u64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub product: BelongsTo<Product>,
}

#[factory(ProductAlias)]
pub struct ProductAliasFactory;

impl ProductAliasFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ProductAlias> {
        create!(ProductAlias {
            product: Product::factory(),
            name: fake.unique().last_name(),
        })
    }
}

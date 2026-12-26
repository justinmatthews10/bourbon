use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::Product;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ImageKind {
    LicensedPhoto,
    GenericIllustration,
}

/// The stock image of a bourbon. `created_at` is the date it was added.
#[model]
pub struct Image {
    pub id: u64,
    pub product_id: u64,
    pub kind: ImageKind,
    /// Where the file is in public storage.
    pub path: String,
    /// Only our own illustrations have none.
    pub source_url: Option<String>,
    pub license: String,
    pub credit: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub product: BelongsTo<Product>,
}

#[factory(Image)]
pub struct ImageFactory;

impl ImageFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Image> {
        create!(Image {
            product: Product::factory(),
            kind: ImageKind::LicensedPhoto,
            path: format!("products/{}.jpg", fake.uuid()),
            source_url: fake.url(),
            license: "CC BY-SA 4.0",
            credit: fake.name(),
        })
    }
}

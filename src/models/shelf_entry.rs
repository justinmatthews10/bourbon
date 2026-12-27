use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Product, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ShelfState {
    /// At least one bottle is sealed or open. It follows from the bottles, so nothing else sets it.
    Owned,
    Tasted,
    Wishlist,
}

/// How things were before the first bottle was added.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum StateBefore {
    OffShelf,
    Tasted,
    Wishlist,
}

/// A bourbon on someone's shelf, once per person. Change it through `stash`, which keeps the state right.
#[model]
pub struct ShelfEntry {
    pub id: u64,
    pub user_id: u64,
    pub product_id: u64,
    pub state: ShelfState,
    /// Set while the state follows from bottles, finished ones included. `None` once the person chooses a state by hand.
    pub state_before_bottles: Option<StateBefore>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub product: BelongsTo<Product>,
}

#[factory(ShelfEntry)]
pub struct ShelfEntryFactory;

impl ShelfEntryFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<ShelfEntry> {
        create!(ShelfEntry {
            user: User::factory(),
            product: Product::factory().approved(),
            state: ShelfState::Tasted,
        })
    }
}

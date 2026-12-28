//! The letters on Blanton's stoppers. Eight different ones spell the name, whichever Blanton's they come from.

use laravel::db;
use laravel::validation::InvalidInput;
use serde::Serialize;

use crate::models::{BottleStatus, Product, StopperLetter, User};
use crate::stash::NewBottles;

/// One letter of someone's set.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, db::FromRow)]
pub struct Stopper {
    pub letter: StopperLetter,
    /// The whiskey it came from. With several bottles of this letter, an open one goes before a sealed or finished one.
    pub whiskey: String,
    pub status: BottleStatus,
    /// How many more bottles have the same letter.
    pub spares: i64,
}

/// Every whiskey of the brand has them, so a new one in the catalog counts by itself.
pub fn has_letter(product: &Product) -> bool {
    let brand = product.brand.chars().filter(|letter| letter.is_alphanumeric());
    brand.flat_map(char::to_lowercase).eq("blantons".chars())
}

/// The letters someone has. `except` leaves one bottle out: the one whose letter is being chosen.
pub async fn of(user: &User, except: Option<u64>) -> laravel::Result<Vec<Stopper>> {
    found(user.id, except, true).await
}

/// A friend's set has only the letters of sealed and open bottles. With more letters than bottles, it would say that
/// they finished some.
pub(super) async fn found(owner_id: u64, except: Option<u64>, shows_all: bool) -> laravel::Result<Vec<Stopper>> {
    let except = except.unwrap_or(0);
    db::query!(
        "select distinct on (bottles.stopper_letter)
            bottles.stopper_letter as letter, products.name as whiskey, bottles.status,
            count(*) over (partition by bottles.stopper_letter) - 1 as spares
        from bottles join products on products.id = bottles.product_id
        where bottles.user_id = {owner_id} and bottles.stopper_letter is not null and bottles.id <> {except}
            and ({shows_all}::bool or (bottles.status <> 'finished' and products.status = 'approved'))
        order by bottles.stopper_letter,
            case bottles.status when 'open' then 0 when 'sealed' then 1 else 2 end, bottles.id"
    )
    .select_as::<Stopper>()
    .await
}

/// Fails with a message for the letter's field if these bottles can't have the one that was chosen.
pub(super) fn check(product: &Product, new: &NewBottles) -> laravel::Result<()> {
    let problem = match new.stopper_letter {
        Some(_) if !has_letter(product) => "Only a Blanton's stopper has a letter.",
        Some(_) if new.count > 1 => "Each bottle has its own letter. Add them one by one after you save.",
        _ => return Ok(()),
    };
    Err(InvalidInput::new().with("stopper_letter", problem).into())
}

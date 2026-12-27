use laravel::numeric::Decimal;
use laravel::time::civil::Date;

use crate::rules::SingleLine;

/// The "Add bottle" form. One to 24 bottles of the same bourbon that share everything here.
#[laravel::input]
#[validate(authenticated)]
#[derive(Clone, Debug)]
pub struct NewBottles {
    #[validate(invalid = "Choose a release from the list, or none.")]
    pub release_id: Option<u64>,
    #[serde(default = "one")]
    #[validate(between(1, 24).message("Enter a whole number from 1 to 24."), invalid = "Enter a whole number from 1 to 24.")]
    pub count: u8,
    /// `None` means not known. A gift is 0.
    #[validate(decimal(0, 2).message("Enter a price from 0 to 999,999.99, with at most 2 decimals."), between(0, 999_999.99).message("Enter a price from 0 to 999,999.99, with at most 2 decimals."), invalid = "Enter a price from 0 to 999,999.99, with at most 2 decimals.")]
    pub price: Option<Decimal>,
    #[validate(max_length(255).message("Use :max characters or fewer."), SingleLine)]
    pub store: Option<String>,
    #[validate(invalid = "Enter a date, or leave it empty.")]
    pub purchase_date: Option<Date>,
    #[serde(default = "usual_size")]
    #[validate(one_of(["375", "700", "750", "1000", "1750"]).message("Choose a size from the list."), invalid = "Choose a size from the list.")]
    pub size_ml: i16,
    /// The newest bottle of this bourbon that the page showed, 0 for none. If there's a newer one by now, nothing is
    /// added, so sending the same form twice adds its bottles once. `None` skips that check.
    pub shown_newest: Option<u64>,
}

/// One sealed 750 ml bottle with nothing filled in, for the fastest way to add.
impl Default for NewBottles {
    fn default() -> Self {
        Self {
            release_id: None,
            count: one(),
            price: None,
            store: None,
            purchase_date: None,
            size_ml: usual_size(),
            shown_newest: None,
        }
    }
}

fn one() -> u8 {
    1
}

fn usual_size() -> i16 {
    750
}

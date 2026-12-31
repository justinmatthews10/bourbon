use laravel::numeric::Decimal;
use laravel::time::civil::Date;
use serde_json::{Map, Value};

use crate::models::StopperLetter;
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
    #[validate(decimal(0, 2).message("Enter an amount from 0 to 999,999.99, like 45.50."), between(0, 999_999.99).message("Enter an amount from 0 to 999,999.99, like 45.50."), invalid = "Enter an amount from 0 to 999,999.99, like 45.50.")]
    pub price: Option<Decimal>,
    #[validate(max_length(255).message("Use :max characters or fewer."), SingleLine)]
    pub store: Option<String>,
    #[validate(invalid = "Enter a date, or leave it empty.")]
    pub purchase_date: Option<Date>,
    #[serde(default = "usual_size")]
    #[validate(one_of(["375", "700", "750", "1000", "1750"]).message("Choose a size from the list."), invalid = "Choose a size from the list.")]
    pub size_ml: i16,
    /// Only for one Blanton's at a time.
    #[validate(invalid = "Choose a letter, or \"Not sure yet\".")]
    pub stopper_letter: Option<StopperLetter>,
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
            stopper_letter: None,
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

/// Reads the form's numbers the way people type them, before they're checked.
pub fn as_typed(form: &mut Map<String, Value>) {
    // Emptied by hand, which isn't the same as left out: that means one.
    if form.get("count") == Some(&Value::Null) {
        form.insert("count".to_owned(), 0.into());
    }
    amount_as_typed(form, "price");
}

/// "$1,200.50" loses its dollar sign and its thousands comma. Any other comma stays, so "45,50" is refused instead of
/// becoming 4,550.
pub fn amount_as_typed(form: &mut Map<String, Value>, field: &str) {
    let Some(Value::String(written)) = form.get_mut(field) else {
        return;
    };
    let typed = written.trim();
    let amount = typed.strip_prefix('$').map_or(typed, str::trim_start);
    let whole = amount.split_once('.').map_or(amount, |(whole, _)| whole);
    let mut groups = whole.split(',');
    let first = groups.next().is_some_and(|digits| (1..=3).contains(&digits.len()));
    if !whole.contains(',') {
        *written = amount.to_owned();
    } else if first && groups.all(|digits| digits.len() == 3) {
        *written = amount.replace(',', "");
    }
}

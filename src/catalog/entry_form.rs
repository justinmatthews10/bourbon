//! A bourbon's fields as an admin typed them, and what has to be right before they're saved.

use laravel::numeric::Decimal;
use laravel::validation::InvalidInput;

use crate::catalog::label_rules::broken_rules;
use crate::models::{Availability, PriceRange, ReleaseKind, Style};
use crate::rules::{LabelText, SingleLine};

#[laravel::input]
#[validate(authenticated)]
pub struct EntryForm {
    #[validate(required.message("Enter the name."), LabelText)]
    pub name: String,
    #[validate(required.message("Enter the brand."), LabelText)]
    pub brand: String,
    #[validate(required.message("Enter the distillery."), LabelText)]
    pub distillery_name: String,
    #[serde(default)]
    #[validate(distinct.message("Choose each style once."), invalid = "Choose styles from the list.")]
    pub styles: Vec<Style>,
    #[validate(bail, decimal(0, 2).message("Enter the proof, from 80 to 200, with at most 2 decimals."), between(0.01, 200).message("Enter the proof, from 80 to 200, with at most 2 decimals."), invalid = "Enter the proof, from 80 to 200, with at most 2 decimals.")]
    pub proof: Decimal,
    #[validate(between(1, 50).message("Enter whole years from 1 to 50, or leave it empty."), invalid = "Enter whole years from 1 to 50, or leave it empty.")]
    pub age_years: Option<i16>,
    #[validate(required_with(rye_percent, wheat_percent, barley_percent).message("Fill in all four grains, or leave all four empty."), between(0, 100).message("Enter a whole number from 0 to 100."), invalid = "Enter a whole number from 0 to 100.")]
    pub corn_percent: Option<i16>,
    #[validate(required_with(corn_percent, wheat_percent, barley_percent).message("Fill in all four grains, or leave all four empty."), between(0, 100).message("Enter a whole number from 0 to 100."), invalid = "Enter a whole number from 0 to 100.")]
    pub rye_percent: Option<i16>,
    #[validate(required_with(corn_percent, rye_percent, barley_percent).message("Fill in all four grains, or leave all four empty."), between(0, 100).message("Enter a whole number from 0 to 100."), invalid = "Enter a whole number from 0 to 100.")]
    pub wheat_percent: Option<i16>,
    #[validate(required_with(corn_percent, rye_percent, wheat_percent).message("Fill in all four grains, or leave all four empty."), between(0, 100).message("Enter a whole number from 0 to 100."), invalid = "Enter a whole number from 0 to 100.")]
    pub barley_percent: Option<i16>,
    #[validate(invalid = "Choose one from the list.")]
    pub price_range: Option<PriceRange>,
    /// For a 750 ml bottle. `None` means not known, so it can't be 0.
    #[validate(decimal(0, 2).message("Enter an amount from 0.01 to 999,999.99, like 45.50, or leave it empty."), between(0.01, 999_999.99).message("Enter an amount from 0.01 to 999,999.99, like 45.50, or leave it empty."), invalid = "Enter an amount from 0.01 to 999,999.99, like 45.50, or leave it empty.")]
    pub store_price: Option<Decimal>,
    #[validate(invalid = "Choose one from the list.")]
    pub availability: Option<Availability>,
    #[validate(max_length(1000).message("Use :max characters or fewer."), SingleLine.message("Write one paragraph, with no line breaks."))]
    pub description: Option<String>,
    /// One per line.
    #[serde(default)]
    pub aliases: Option<String>,
    #[serde(default)]
    pub releases: Vec<ReleaseForm>,
}

#[laravel::input]
pub struct ReleaseForm {
    /// Empty for one that was just added.
    pub id: Option<u64>,
    #[validate(invalid = "Choose one from the list.")]
    pub kind: ReleaseKind,
    #[validate(required.message("Enter what it says on the label."), LabelText)]
    pub label: String,
    #[validate(decimal(0, 2).message("Enter a number above 0, up to 200, with at most 2 decimals."), between(0.01, 200).message("Enter a number above 0, up to 200, with at most 2 decimals."), invalid = "Enter a number above 0, up to 200, with at most 2 decimals.")]
    pub proof: Option<Decimal>,
    #[validate(invalid = "Choose one from the list.")]
    pub availability: Option<Availability>,
}

impl EntryForm {
    pub fn alias_names(&self) -> Vec<&str> {
        let lines = self.aliases.as_deref().unwrap_or_default().lines();
        lines.map(str::trim).filter(|name| !name.is_empty()).collect()
    }

    /// What one field alone can't show. A draft may break the label rules, because it's still being worked on.
    pub fn problems(&self, approved: bool) -> InvalidInput {
        let mut problems = InvalidInput::new();
        self.check_mashbill(&mut problems);
        self.check_aliases(&mut problems);
        self.check_releases(&mut problems);
        if approved {
            self.check_approval(&mut problems);
        }
        problems
    }

    fn check_mashbill(&self, problems: &mut InvalidInput) {
        let grains = [
            self.corn_percent,
            self.rye_percent,
            self.wheat_percent,
            self.barley_percent,
        ];
        if grains.into_iter().flatten().sum::<i16>() > 100 {
            problems.add("corn_percent", "The grains add up to more than 100%.");
        }
    }

    fn check_aliases(&self, problems: &mut InvalidInput) {
        for name in self.alias_names() {
            if let Some(problem) = LabelText::problem(name) {
                let start: String = name.chars().take(30).collect();
                problems.add("aliases", format!("“{start}”: {problem}"));
            }
        }
    }

    fn check_releases(&self, problems: &mut InvalidInput) {
        for (index, release) in self.releases.iter().enumerate() {
            let same = |other: &ReleaseForm| {
                other.kind == release.kind && lowercase(&other.label) == lowercase(&release.label)
            };
            if self.releases.iter().take(index).any(same) {
                problems.add(format!("releases.{index}.label"), "This release is listed twice.");
            }
        }
    }

    fn check_approval(&self, problems: &mut InvalidInput) {
        if self.availability.is_none() {
            problems.add("availability", "Choose how hard it is to find.");
        }
        if self.styles.is_empty() {
            problems.add("styles", "Choose at least one style.");
        }
        for rule in broken_rules(&self.styles, &self.proof, self.age_years, self.corn_percent) {
            problems.add(rule.field(), rule.to_string());
        }
        for (index, release) in self.releases.iter().enumerate() {
            let Some(proof) = &release.proof else { continue };
            // The age and the grains are the bourbon's own, and checked above.
            for rule in broken_rules(&self.styles, proof, None, None) {
                problems.add(format!("releases.{index}.proof"), rule.to_string());
            }
        }
    }
}

/// Letter by letter, as the database does it, so both agree on which labels are the same.
fn lowercase(label: &str) -> String {
    label.chars().filter_map(|c| c.to_lowercase().next()).collect()
}

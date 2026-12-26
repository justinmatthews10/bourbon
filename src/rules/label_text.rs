use laravel::validation::{Field, RuleError, ValidationRule};

/// For names on a label: a bourbon, brand, distillery, other name or release.
pub struct LabelText;

impl LabelText {
    pub fn problem(text: &str) -> Option<&'static str> {
        if text.chars().count() > 255 {
            Some("Use 255 characters or fewer.")
        } else if text.contains(char::is_control) {
            Some("Keep this on one line, with no tabs.")
        } else if !text.contains(|c: char| c.is_ascii_alphanumeric()) {
            // The database compares names by their letters and digits, and refuses one without any.
            Some("Use at least one letter or number.")
        } else {
            None
        }
    }
}

impl ValidationRule for LabelText {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let text = field.value.and_then(|value| value.as_str());

        match text.and_then(Self::problem) {
            Some(problem) => Err(field.reject(problem)),
            None => Ok(()),
        }
    }
}

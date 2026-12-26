use laravel::validation::{Field, RuleError, ValidationRule};

/// For names on a label: a bourbon, brand, distillery, other name or release.
pub struct LabelText;

impl LabelText {
    pub fn problem(text: &str) -> Option<String> {
        Self::problem_within(text, 255)
    }

    pub fn problem_within(text: &str, longest: usize) -> Option<String> {
        if text.chars().count() > longest {
            Some(format!("Use {longest} characters or fewer."))
        } else if text.contains(char::is_control) {
            Some("Keep this on one line, with no tabs.".to_owned())
        } else if !text.contains(|c: char| c.is_ascii_alphanumeric()) {
            // The database compares names by their letters and digits, and refuses one without any.
            Some("Use at least one letter or number.".to_owned())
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

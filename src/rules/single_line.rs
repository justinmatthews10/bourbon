use laravel::validation::{Field, RuleError, ValidationRule};

/// Rejects line breaks and other control characters. Postgres refuses to store some of them.
pub struct SingleLine;

impl ValidationRule for SingleLine {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let text = field.value.and_then(|value| value.as_str());

        if text.is_some_and(|text| text.contains(char::is_control)) {
            return Err(field.reject("Use only letters, numbers and symbols in your :attribute."));
        }
        Ok(())
    }
}

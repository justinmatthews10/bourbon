use laravel::validation::{Field, RuleError, ValidationRule};

/// For notes, where line breaks are fine. Rejects the other control characters: Postgres refuses to store some of them.
pub struct Paragraphs;

impl ValidationRule for Paragraphs {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let text = field.value.and_then(|value| value.as_str());
        let unusual = |c: char| c.is_control() && !matches!(c, '\n' | '\r' | '\t');

        if text.is_some_and(|text| text.contains(unusual)) {
            return Err(field.reject("Use only letters, numbers, symbols and line breaks."));
        }
        Ok(())
    }
}

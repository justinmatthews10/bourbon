use laravel::validation::{Field, RuleError, ValidationRule};

/// Whether it's taken is for the database to say, when it's saved.
pub struct Username;

/// With one of these, someone could pass for the app or the person who runs it.
const RESERVED: [&str; 19] = [
    "admin",
    "administrator",
    "bourbon",
    "contact",
    "help",
    "helpdesk",
    "info",
    "mod",
    "moderator",
    "official",
    "owner",
    "privacy",
    "root",
    "security",
    "staff",
    "support",
    "system",
    "team",
    "webmaster",
];

const APP: &str = "bourbonrack";

impl Username {
    fn problem(username: &str) -> Option<&'static str> {
        if !username.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            Some("Use only the letters A to Z, numbers and underscores (_).")
        } else if !(3..=20).contains(&username.len()) {
            Some("Use 3 to 20 characters.")
        } else if is_reserved(username) {
            Some("That username can't be used here. Try another.")
        } else {
            None
        }
    }
}

/// `Admin_1` looks as much like the owner as `admin` does.
fn is_reserved(username: &str) -> bool {
    let letters: String = username
        .chars()
        .filter(char::is_ascii_alphabetic)
        .map(|c| c.to_ascii_lowercase())
        .collect();
    RESERVED.contains(&letters.as_str()) || letters.contains(APP)
}

impl ValidationRule for Username {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let text = field.value.and_then(|value| value.as_str());

        match text.and_then(Self::problem) {
            Some(problem) => Err(field.reject(problem)),
            None => Ok(()),
        }
    }
}

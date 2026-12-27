//! Tidies what someone typed into the search box, before it reaches the database.

pub const SEARCH_LENGTH: usize = 100;

/// At most 100 characters on one line. Postgres refuses the NUL character, so control characters become spaces.
/// Text without any letter or digit can't match anything, so it counts as no search.
pub fn clean(typed: &str) -> String {
    let one_line = typed.replace(char::is_control, " ");
    let shortened: String = one_line.trim().chars().take(SEARCH_LENGTH).collect();
    if shortened.chars().any(char::is_alphanumeric) {
        shortened.trim_end().to_owned()
    } else {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn story_2_1_search_text_is_trimmed_and_kept_on_one_line() {
        assert_eq!(clean("  Old  Windmill "), "Old  Windmill");
        assert_eq!(clean("Old\0Windmill\n\t"), "Old Windmill");
        assert_eq!(clean("\0Old"), "Old");
        assert_eq!(clean("W.L. Weller’s 1.5"), "W.L. Weller’s 1.5");
    }

    #[test]
    fn story_2_1_search_text_is_capped_at_100_characters() {
        assert_eq!(clean(&"é".repeat(100)), "é".repeat(100));
        assert_eq!(clean(&"é".repeat(101)), "é".repeat(100));
        assert_eq!(clean(&format!("{} b", "a".repeat(99))), "a".repeat(99));
        assert_eq!(clean(&format!("{}abc", " ".repeat(100))), "abc");
    }

    #[test]
    fn story_2_1_only_punctuation_is_no_search() {
        for typed in ["", "  ", "?!", "%", "_", "\0", "🥃"] {
            assert_eq!(clean(typed), "", "{typed:?}");
        }
        assert_eq!(clean("% 7"), "% 7");
    }
}

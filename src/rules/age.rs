use laravel::time::civil::Date;
use laravel::validation::{Field, RuleError, ValidationRule};

const LEGAL_AGE: i16 = 21;
const OLDEST_AGE: i16 = 120;

/// A believable date of birth of someone who is 21 or older today, US Eastern time.
pub struct DateOfBirth;

impl ValidationRule for DateOfBirth {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        // A value that isn't a date already fails on the field's type.
        let Some(born) = field.value.and_then(|value| value.as_str()?.parse::<Date>().ok()) else {
            return Ok(());
        };
        let today = laravel::now()
            .in_tz("America/New_York")
            .map_err(laravel::Error::from)?
            .date();

        if born > today {
            return Err(field.reject("That date's in the future. Pick today or earlier."));
        }
        if has_turned(OLDEST_AGE, born, today) {
            return Err(field.reject("Check the year of your date of birth."));
        }
        if !has_turned(LEGAL_AGE, born, today) {
            return Err(field.reject(format!(
                "You must be 21 or older to use {}.",
                laravel::config().app.name
            )));
        }
        Ok(())
    }
}

/// Someone born on February 29 has their birthday on March 1 in other years.
fn has_turned(age: i16, born: Date, today: Date) -> bool {
    (today.year(), today.month(), today.day()) >= (born.year() + age, born.month(), born.day())
}

#[cfg(test)]
mod tests {
    use laravel::time::civil::date;

    use super::has_turned;

    #[test]
    fn story_0_2_age_counts_from_the_birthday() {
        let born = date(2005, 6, 1);
        assert!(!has_turned(21, born, date(2026, 5, 31)));
        assert!(has_turned(21, born, date(2026, 6, 1)));
        assert!(has_turned(21, born, date(2027, 1, 1)));
    }

    #[test]
    fn story_0_2_leap_day_birthdays_count_from_march_1() {
        let born = date(2004, 2, 29);
        assert!(!has_turned(21, born, date(2025, 2, 28)));
        assert!(has_turned(21, born, date(2025, 3, 1)));
        assert!(has_turned(24, born, date(2028, 2, 29)));
    }
}

use laravel::prelude::*;
use laravel::time::civil::Date;

/// Earlier than any bottle on a shelf. A year like 0026 is a typing mistake.
const OLDEST_YEAR: i16 = 1900;

/// What's wrong with a day someone says something happened on, or `None`. For purchase, opened, finished and tasting
/// dates.
pub fn problem(on: Date) -> Option<&'static str> {
    if on > latest_today() {
        Some("That date's in the future. Pick today or earlier.")
    } else if on.year() < OLDEST_YEAR {
        Some("Check the year of that date.")
    } else {
        None
    }
}

/// The date where the day starts first on earth, UTC+14. People's own today can be ahead of the server's.
fn latest_today() -> Date {
    laravel::now().plus(14.hours()).date()
}

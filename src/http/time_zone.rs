use laravel::prelude::*;
use laravel::time::tz::TimeZone;

/// Set by `lib/time-zone.ts` in the browser, so it isn't encrypted and can hold anything.
pub const TIME_ZONE: &str = "time_zone";

/// Where the person is, by their browser. UTC until it has said so, or if it says something we don't know.
pub fn of(request: &Request) -> TimeZone {
    let zone = request.cookie(TIME_ZONE).and_then(|name| TimeZone::get(&name).ok());
    zone.filter(|zone| !zone.is_unknown()).unwrap_or(TimeZone::UTC)
}

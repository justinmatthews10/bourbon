use std::time::Duration;

/// How long until someone can try again, as people say it: "13 seconds", "1 minute", "12 minutes".
pub fn in_words(wait: Duration) -> String {
    let seconds = wait.as_millis().div_ceil(1000).max(1);
    let (count, unit) = if seconds < 60 {
        (seconds, "second")
    } else {
        (seconds.div_ceil(60), "minute")
    };
    let plural = if count == 1 { "" } else { "s" };

    format!("{count} {unit}{plural}")
}

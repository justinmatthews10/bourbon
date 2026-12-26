use laravel::http::client;
use laravel::prelude::*;
use laravel::validation::{Field, RuleError, ValidationRule};
use sha1::{Digest, Sha1};

/// Rejects passwords listed by Have I Been Pwned. Only the first 5 characters of the password's
/// SHA-1 hash leave the server. If the service is down the password is accepted, so an outage
/// there can't stop sign-ups here.
pub struct NotBreached;

impl ValidationRule for NotBreached {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(password) = field.value.and_then(|value| value.as_str()) else {
            return Ok(());
        };

        match is_breached(password).await {
            Ok(true) => Err(field
                .reject("This password has appeared in a data breach, so it's easy to guess. Choose a different one.")),
            Ok(false) => Ok(()),
            Err(error) => {
                tracing::warn!(%error, "breached password check skipped");
                Ok(())
            }
        }
    }
}

async fn is_breached(password: &str) -> laravel::Result<bool> {
    let hash = Sha1::digest(password)
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect::<String>();
    let (prefix, suffix) = hash.split_at(5);

    let response = client::get(format!("https://api.pwnedpasswords.com/range/{prefix}"))
        // Hides from the network how many matches came back. Padding rows have a count of 0.
        .header("Add-Padding", "true")
        // The hash prefix is part of the address, and failures are logged.
        .redact_url()
        .timeout(3.seconds())
        .await?;
    if !response.successful() {
        return Err(laravel::Error::msg(format!("status {}", response.status())));
    }

    Ok(response
        .text()
        .lines()
        .filter_map(|line| line.trim().split_once(':'))
        .any(|(listed, count)| listed == suffix && count != "0"))
}

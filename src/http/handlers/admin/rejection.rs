use laravel::db;
use laravel::prelude::*;
use laravel::time::Timestamp;

use super::catalog;
use crate::catalog::review;
use crate::models::{Product, ProductStatus};
use crate::rules::SingleLine;

#[laravel::input]
#[validate(authenticated)]
pub struct Rejection {
    #[validate(
        max_length(500).message("Use :max characters or fewer."),
        SingleLine.message("Write one paragraph, with no line breaks.")
    )]
    reason: Option<String>,
    shown_version: Option<Timestamp>,
}

pub async fn store(product: Product, Valid(form): Valid<Rejection>) -> laravel::Result<Redirect> {
    let rejected = db::transaction(async |_| {
        let entry = review::unchanged(product.id, form.shown_version).await?;
        // People may have an approved bourbon on their shelf, so it can't be taken away again.
        let Some(entry) = entry.filter(|entry| entry.status != ProductStatus::Approved) else {
            return Ok(false);
        };
        review::reject(entry, form.reason.as_deref()).await?;
        Ok(true)
    })
    .await?;

    Ok(if rejected {
        redirect!(catalog::index).with("status", format!("“{}” is rejected.", product.name))
    } else {
        redirect!(catalog::show, &product).with(
            "status",
            "This entry changed after you opened it, so it wasn't rejected. This is how it looks now.",
        )
    })
}

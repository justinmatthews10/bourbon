use laravel::inertia::{self, Page, props};

use crate::models::{Product, ProductStatus};

pub mod catalog;
pub mod merge;
pub mod rejection;

pub async fn index() -> laravel::Result<Page> {
    let waiting = Product::query()
        .filter(Product::status.eq(ProductStatus::Draft))
        .count()
        .await?;

    Ok(inertia::render("Admin/Index", props! { waiting }))
}

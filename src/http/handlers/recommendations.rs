use laravel::inertia::{self, Page, props};

/// Only says what's coming (docs/product/decisions.md E).
pub async fn index() -> Page {
    inertia::render("Recommendations/Index", props! {})
}

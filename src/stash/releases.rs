use laravel::validation::InvalidInput;

use crate::models::Release;

/// Fails with a message for `release_id` unless it's one of the bourbon's own, or none.
pub(super) async fn check(product_id: u64, release_id: Option<u64>) -> laravel::Result<()> {
    let Some(release_id) = release_id else {
        return Ok(());
    };
    let own = Release::query().filter(Release::product_id.eq(product_id));
    // Compared here, not in the query: the id comes from a form, and can be one the database can't even hold.
    if own.pluck(Release::id).await?.contains(&release_id) {
        return Ok(());
    }
    let problem = "Choose a release from the list, or none.";
    Err(InvalidInput::new().with("release_id", problem).into())
}

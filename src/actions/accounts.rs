use laravel::cache;
use laravel::db::{self, col};

use crate::models::User;

/// Deletes the account and everything that belongs to it. Whatever a later feature stores about a
/// person has to be deleted here too.
pub async fn delete(user: User) -> laravel::Result<()> {
    db::transaction(async |_| {
        db::table("sessions")
            .filter(col("user_id").eq(user.id))
            .delete()
            .await?;
        // Where the framework keeps an unused password reset link.
        cache::forget(&format!("password_reset:web:{}", user.id)).await?;
        user.delete().await
    })
    .await
}

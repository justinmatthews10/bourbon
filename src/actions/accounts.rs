use laravel::cache;
use laravel::db::{self, col};

use crate::models::{Role, User};

/// Deletes the account and everything that belongs to it. Whatever a later feature stores about a
/// person has to be deleted here too.
///
/// Returns whether it was deleted: the only admin stays, or nobody could approve bourbons.
pub async fn delete(user: User) -> laravel::Result<bool> {
    db::transaction(async |_| {
        // Locked, so two admins who delete at the same moment can't both go.
        let admins = User::query()
            .filter(User::role.eq(Role::Admin))
            .order_by(User::id)
            .lock_for_update()
            .get()
            .await?;
        if is_only_admin(&user, &admins) {
            return Ok(false);
        }

        db::table("sessions")
            .filter(col("user_id").eq(user.id))
            .delete()
            .await?;
        // Where the framework keeps an unused password reset link.
        cache::forget(&format!("password_reset:web:{}", user.id)).await?;
        user.delete().await?;
        Ok(true)
    })
    .await
}

fn is_only_admin(user: &User, admins: &[User]) -> bool {
    matches!(admins, [admin] if admin.id == user.id)
}

/// For the page, which says so before anyone tries.
pub async fn is_kept_as_only_admin(user: &User) -> laravel::Result<bool> {
    let admins = User::query().filter(User::role.eq(Role::Admin)).get().await?;
    Ok(is_only_admin(user, &admins))
}

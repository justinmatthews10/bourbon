use laravel::cache;
use laravel::db::{self, col};

use crate::models::{Role, User};
use crate::photos;

/// Deletes the account and everything that belongs to it. The database deletes the shelf, bottles and tastings along
/// with the person's row. Photos become nobody's at that moment, and their files are deleted right after, or later if
/// storage is down. Whatever a later feature stores in another way has to be deleted here too.
///
/// Returns whether it was deleted: the only admin stays, or nobody could approve bourbons.
pub async fn delete(user: User) -> laravel::Result<bool> {
    // A merge can be moving this person's bottles at the same moment. Then one of the two starts over.
    let deleted = db::transaction_with_attempts(3, async |_| {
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
        user.clone().delete().await?;
        Ok(true)
    })
    .await?;
    photos::clean_up_soon();
    Ok(deleted)
}

fn is_only_admin(user: &User, admins: &[User]) -> bool {
    matches!(admins, [admin] if admin.id == user.id)
}

/// For the page, which says so before anyone tries.
pub async fn is_kept_as_only_admin(user: &User) -> laravel::Result<bool> {
    let admins = User::query().filter(User::role.eq(Role::Admin)).get().await?;
    Ok(is_only_admin(user, &admins))
}

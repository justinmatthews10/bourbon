use laravel::console::{Console, command};
use laravel::model::update;

use crate::models::{Role, User};

/// Make an existing account an admin.
#[command("user:promote-admin")]
pub async fn promote_admin(
    /// The email the person signs in with.
    email: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    // The same shape sign-up stores.
    let email = email.trim().to_lowercase();

    let Some(mut user) = User::first_where(User::email.eq(&email)).await? else {
        console.error(format!("No account uses {email}. Sign up first, then run this again."));
        return Ok(1);
    };

    if user.role == Role::Admin {
        console.info(format!("{email} is already an admin."));
    } else {
        update!(user { role: Role::Admin }).await?;
        console.success(format!("{email} is now an admin."));
    }

    Ok(0)
}

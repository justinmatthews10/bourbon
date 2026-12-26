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
    } else if user.email_verified_at.is_none() {
        // Anyone can sign up with someone else's email. Its owner has to show up first.
        console.error(format!(
            "Nobody has confirmed that {email} is theirs. Log in with Google, or reset the password by email, then run this again."
        ));
        return Ok(1);
    } else {
        update!(user { role: Role::Admin }).await?;
        console.success(format!("{email} is now an admin."));
    }

    Ok(0)
}

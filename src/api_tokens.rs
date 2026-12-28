//! Logins of a phone app. Each has a random token, which the app sends with every request. The database keeps only its
//! SHA-256, so nobody can log in with what a leaked copy of it holds.

use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use sha2::{Digest, Sha256};

use crate::models::{ApiToken, User};
use crate::stash::lock;

const DAYS: i32 = 90;
/// Someone who logs in again and again keeps only their newest logins.
const MOST_PER_PERSON: u64 = 20;

/// What the app gets to keep. The token is never shown again.
pub struct NewToken {
    pub token: String,
    pub expires_at: Timestamp,
}

/// Only for someone who just proved that the account is theirs. `None` for an account without a password.
pub async fn issue(user: &User) -> laravel::Result<Option<NewToken>> {
    let Some(password_mark) = password_mark(user) else {
        return Ok(None);
    };
    let token = laravel::str::random(48);
    let expires_at: Timestamp = (laravel::now() + DAYS.days()).into();
    let (user, token_hash) = (user.clone(), sha256(&token));
    db::transaction(async move |_| {
        // One login at a time for each person. Two at once would each delete the other as "not one of the newest".
        lock::person(&user).await?;
        create!(ApiToken {
            user_id: user.id,
            token_hash: token_hash,
            password_mark: password_mark,
            expires_at: expires_at,
        })
        .await?;

        let newest = ApiToken::query()
            .filter(ApiToken::user_id.eq(user.id))
            .filter(ApiToken::is_current())
            .order_by(ApiToken::id.desc())
            .limit(MOST_PER_PERSON)
            .pluck(ApiToken::id)
            .await?;
        ApiToken::query()
            .filter(ApiToken::user_id.eq(user.id))
            .filter(ApiToken::id.is_not_in(newest))
            .delete()
            .await?;
        Ok(())
    })
    .await?;

    Ok(Some(NewToken { token, expires_at }))
}

/// Ends the login that this token stands for.
pub async fn end(token: &str) -> laravel::Result<()> {
    ApiToken::query()
        .filter(ApiToken::token_hash.eq(sha256(token)))
        .delete()
        .await?;
    Ok(())
}

pub async fn end_all(user: &User) -> laravel::Result<()> {
    ApiToken::query().filter(ApiToken::user_id.eq(user.id)).delete().await?;
    Ok(())
}

/// How many logins still work.
pub async fn count(user: &User) -> laravel::Result<u64> {
    let Some(password_mark) = password_mark(user) else {
        return Ok(0);
    };
    ApiToken::query()
        .filter(ApiToken::user_id.eq(user.id))
        .filter(ApiToken::password_mark.eq(password_mark))
        .filter(ApiToken::is_current())
        .count()
        .await
}

fn password_mark(user: &User) -> Option<String> {
    user.password.as_ref().map(|password| sha256(password.as_str()))
}

fn sha256(text: &str) -> String {
    Sha256::digest(text).iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Finds the person by the token in the `Authorization: Bearer` header. Cookies don't count here.
#[singleton]
pub struct ByToken;

impl RequestGuard for ByToken {
    type User = User;

    async fn user(&self, request: &mut Request) -> laravel::Result<Option<User>> {
        let refused = || laravel::abort(401).with_header("WWW-Authenticate", "Bearer");
        let hash = request.bearer_token().map(sha256).ok_or_else(refused)?;
        let token = ApiToken::query()
            .filter(ApiToken::token_hash.eq(hash))
            .filter(ApiToken::is_current())
            .with(ApiToken::user)
            .first()
            .await?
            .ok_or_else(refused)?;

        let user = (*token.user).clone();
        if password_mark(&user).as_ref() != Some(&token.password_mark) {
            return Err(refused());
        }
        Ok(Some(user))
    }
}

use laravel::db::Condition;
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

/// One login of a phone app. Only `api_tokens` makes, checks and ends these.
#[model]
pub struct ApiToken {
    pub id: u64,
    pub user_id: u64,
    #[serde(skip)]
    pub token_hash: String,
    /// Stands for the password it was made with. Once that changes, the token doesn't work any more.
    #[serde(skip)]
    pub password_mark: String,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl ApiToken {
    pub fn is_current() -> Condition {
        ApiToken::expires_at.gt(laravel::now())
    }
}

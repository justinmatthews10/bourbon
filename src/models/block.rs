use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

/// `user` doesn't want to be found or asked by `blocked`, who isn't told.
#[model]
pub struct Block {
    pub id: u64,
    pub user_id: u64,
    pub blocked_id: u64,
    /// Theirs when they were blocked. A new one is none of `user`'s business.
    pub username: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub blocked: BelongsTo<User>,
}

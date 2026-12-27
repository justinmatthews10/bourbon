use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Bottle, User};

/// Someone's own picture of one bottle. Only `photos` changes these rows: each stands for files in storage too.
#[model]
pub struct Photo {
    pub id: u64,
    /// `None` once it's nobody's any more. Its files are then deleted.
    pub user_id: Option<u64>,
    /// `None` until the uploaded file is checked, and again once the bottle is gone.
    pub bottle_id: Option<u64>,
    /// Random, so an address in storage tells nothing about the person or the bottle.
    #[serde(skip)]
    pub name: String,
    /// The upload address works until then. `None` once the uploaded file is gone for good.
    pub upload_until: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
    #[belongs_to]
    pub bottle: BelongsTo<Option<Bottle>>,
}

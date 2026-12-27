use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde_json::{Value, json};

use crate::models::{Product, User};

/// Where a catalog entry came from: a person, or a Claude draft file. Its review status is the product's status.
#[model]
pub struct Submission {
    pub id: u64,
    pub product_id: u64,
    /// `None` for Claude drafts, and once the person deletes their account.
    pub submitter_id: Option<u64>,
    /// Set only for Claude drafts.
    pub draft_file: Option<String>,
    /// What was sent in, before any edits.
    pub proposed: Value,
    #[default]
    pub sources: Json<Vec<String>>,
    /// Why the admin turned it down, in words meant for the person who sent it.
    pub rejection_reason: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub product: BelongsTo<Product>,
    #[belongs_to]
    pub submitter: BelongsTo<Option<User>>,
}

#[factory(Submission)]
pub struct SubmissionFactory;

impl SubmissionFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<Submission> {
        create!(Submission {
            product: Product::factory(),
            submitter: User::factory(),
            proposed: json!({}),
        })
    }
}

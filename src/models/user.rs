use laravel::auth::{Authenticatable, RememberToken, policy};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::{Bottle, Photo, ShelfEntry, Tasting};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    User,
    Admin,
}

/// How someone's shelf is sorted (story 1.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ShelfSort {
    RecentlyAdded,
    Name,
    MyRating,
    Rarity,
    Proof,
    OpenFirst,
}

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    /// Never set from a web form.
    #[default]
    pub role: Role,
    #[serde(skip)]
    pub date_of_birth: Option<Date>,
    pub email_verified_at: Option<Timestamp>,
    /// Empty for people who only log in with Google.
    #[serde(skip)]
    pub password: Option<PasswordHash>,
    /// Google's own number for the person. It stays the same when their email changes.
    #[serde(skip)]
    pub google_id: Option<String>,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[default]
    pub shelf_sort: ShelfSort,
    /// How others find this person. `None` means nobody can. Compared in lower case.
    pub username: Option<String>,
    /// Whether friends see what they own and tasted, with stars and flavors.
    #[default]
    pub shares_stash: bool,
    #[default]
    pub shares_wishlist: bool,
    #[default]
    pub shares_notes: bool,
    /// When they last opened Friends.
    pub friends_seen_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub shelf_entries: HasMany<ShelfEntry>,
    #[has_many]
    pub bottles: HasMany<Bottle>,
    #[has_many]
    pub tastings: HasMany<Tasting>,
    #[has_many]
    pub photos: HasMany<Photo>,
}

impl User {
    /// Lets this person log in with Google from now on. Returns whether their password was removed.
    pub async fn link_google(&mut self, google_id: String) -> laravel::Result<bool> {
        if self.email_verified_at.is_some() {
            update!(self { google_id: google_id }).await?;
            return Ok(false);
        }

        // Whoever chose this password never proved the email is theirs. Clearing it also logs them out.
        let had_password = self.password.is_some();
        update!(self {
            google_id: google_id,
            password: None,
            email_verified_at: laravel::now()
        })
        .await?;
        Ok(had_password)
    }
}

pub struct AdminPolicy;

#[policy]
impl AdminPolicy {
    pub fn access(user: &User) -> bool {
        user.role == Role::Admin
    }
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Self::new(&user.email).with_name(&user.name)
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            date_of_birth: Date::constant(1985, 6, 15),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}

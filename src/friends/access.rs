//! Who is whose friend. Asked again for every page, so being removed or blocked, or a switch that's turned off, counts
//! from the next request on.

use laravel::auth::Authenticated;
use laravel::db::{self, Builder, Raw};
use serde::Serialize;

use crate::models::User;

/// Someone who agreed to share with the person looking. Only this file can make one.
///
/// It holds no email, date of birth or anything else that friends never see. What it sends to a page is the id and the
/// two names: the switches are for the server to follow.
#[derive(Clone, Debug, Serialize)]
pub struct Friend {
    id: u64,
    name: String,
    username: Option<String>,
    #[serde(skip)]
    shares_stash: bool,
    #[serde(skip)]
    shares_wishlist: bool,
    #[serde(skip)]
    shares_notes: bool,
}

impl Friend {
    fn new(user: User) -> Self {
        Self {
            id: user.id,
            name: user.name,
            username: user.username,
            shares_stash: user.shares_stash,
            shares_wishlist: user.shares_wishlist,
            shares_notes: user.shares_notes,
        }
    }

    pub fn id(&self) -> u64 {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// `None` after they removed it. They're still a friend.
    pub fn username(&self) -> Option<&str> {
        self.username.as_deref()
    }

    /// What they own and tasted, with stars and flavors.
    pub fn shares_stash(&self) -> bool {
        self.shares_stash
    }

    pub fn shares_wishlist(&self) -> bool {
        self.shares_wishlist
    }

    /// Notes belong to a rating, so without the stash there are none to see either.
    pub fn shares_notes(&self) -> bool {
        self.shares_notes && self.shares_stash
    }
}

/// The person's friend with this id. A 404 for anyone else, the same as for someone who doesn't exist.
pub async fn friend(viewer: &User, id: u64) -> laravel::Result<Friend> {
    let friend = friends_of(viewer).find_or_fail(id).await?;
    Ok(Friend::new(friend))
}

/// The person themselves, the way their friends get them. For their own preview, so it takes nobody else.
pub fn as_friends_see(me: &Authenticated<User>) -> Friend {
    Friend::new((**me).clone())
}

/// All of the person's friends, by name.
pub async fn friends(viewer: &User) -> laravel::Result<Vec<Friend>> {
    let friends = friends_of(viewer)
        .order_by(db::raw!("lower(users.name)"))
        .order_by(User::id)
        .get()
        .await?;
    Ok(friends.into_iter().map(Friend::new).collect())
}

/// Blocking someone deletes the friendship. Looking at blocks here too means a row left behind can't show anything.
fn friends_of(viewer: &User) -> Builder<User> {
    let viewer_id = viewer.id;
    let is_friend = db::raw!(
        "users.id in (
            select high_user_id from friendships where low_user_id = {viewer_id} and state = 'accepted'
            union all
            select low_user_id from friendships where high_user_id = {viewer_id} and state = 'accepted'
        )"
    );
    User::query().filter(is_friend).filter(not_blocked(viewer))
}

/// Whoever the person didn't block, and wasn't blocked by.
pub(super) fn not_blocked(viewer: &User) -> Raw {
    let viewer_id = viewer.id;
    db::raw!(
        "not exists (
            select 1 from blocks
            where (user_id = {viewer_id} and blocked_id = users.id) or (user_id = users.id and blocked_id = {viewer_id})
        )"
    )
}

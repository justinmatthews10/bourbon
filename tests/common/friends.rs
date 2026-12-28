use app::models::{Block, Friendship, FriendshipState, User};
use laravel::model::{create, update};

/// Makes two people friends without the pages for it. The first one asked.
pub async fn befriend(one: &User, other: &User) -> laravel::Result<Friendship> {
    between(one, other, FriendshipState::Accepted).await
}

/// `asker` asked `other`, and this is how it stands.
pub async fn between(asker: &User, other: &User, state: FriendshipState) -> laravel::Result<Friendship> {
    let (low, high) = Friendship::pair(asker.id, other.id);
    create!(Friendship {
        low_user_id: low,
        high_user_id: high,
        asked_by: asker.id,
        state: state
    })
    .await
}

pub async fn block(person: &User, blocked: &User) -> laravel::Result<Block> {
    create!(Block {
        user_id: person.id,
        blocked_id: blocked.id,
        username: blocked.username.clone()
    })
    .await
}

/// Someone new who can be found.
pub async fn with_username(username: &str) -> laravel::Result<User> {
    create!(User::factory() { username: username }).await
}

/// Which switches are on: stash, wishlist and notes.
pub async fn share(person: &mut User, (stash, wishlist, notes): (bool, bool, bool)) -> laravel::Result<()> {
    update!(person {
        shares_stash: stash,
        shares_wishlist: wishlist,
        shares_notes: notes
    })
    .await
}

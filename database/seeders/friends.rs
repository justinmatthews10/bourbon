use laravel::model::create;
use laravel::time::civil::date;

use super::stash::{added, named, rate};
use crate::models::{BottleStatus, Friendship, FriendshipState, User};
use crate::stash::{NewBottles, bottles, shelf};

/// Three friends of the demo person, who share different things. `demo2` has none: the ownership tests need a stranger.
pub async fn seed(demo: &User) -> laravel::Result<()> {
    shares_everything(demo).await?;
    starts_with_the_usual(demo).await?;
    keeps_the_stash_private(demo).await
}

async fn shares_everything(demo: &User) -> laravel::Result<()> {
    let robin = create!(User::factory() {
        name: "Robin Ashdown",
        email: "robin@example.test",
        username: "robin_pours",
        shares_notes: true,
    })
    .await?;
    befriend(&robin, demo).await?;

    let shared = named("Lantern Moth Barrel Proof").await?;
    let bought = NewBottles {
        count: 2,
        ..NewBottles::default()
    };
    if let Some(first) = added(&robin, &shared, &bought).await?.first() {
        bottles::open(&robin, *first, date(2026, 4, 3)).await?;
    }
    let mut tasting = rate(&robin, &shared, date(2026, 4, 3), "5", &["Caramel", "Oak"]).await?;
    laravel::model::update!(tasting {
        nose: "Warm caramel and a new saddle.",
        finish: "Long and dry."
    })
    .await?;

    // Only a finished bottle: to friends it's just Tasted.
    let gone = named("Paper Heron").await?;
    for bottle in added(&robin, &gone, &NewBottles::default()).await? {
        bottles::finish(&robin, bottle, BottleStatus::Sealed, date(2026, 5, 9)).await?;
    }
    rate(&robin, &gone, date(2026, 5, 9), "4", &["Vanilla"]).await?;
    shelf::put_on_wishlist(&robin, named("Crooked Ladder Top Rung").await?.id, None).await?;
    Ok(())
}

async fn starts_with_the_usual(demo: &User) -> laravel::Result<()> {
    let kim = create!(User::factory() { name: "Kim Larkspur", email: "kim@example.test", username: "kim_l" }).await?;
    befriend(demo, &kim).await?;

    // Off the wishlist and into the stash.
    let found = named("Sleepy Anvil Night Shift").await?;
    shelf::put_on_wishlist(&kim, found.id, None).await?;
    added(&kim, &found, &NewBottles::default()).await?;
    rate(
        &kim,
        &named("Salt Owl High Rye").await?,
        date(2026, 6, 1),
        "3.5",
        &["Mint"],
    )
    .await?;
    shelf::mark_tasted(&kim, named("Salt Owl High Rye").await?.id, None).await?;
    Ok(())
}

async fn keeps_the_stash_private(demo: &User) -> laravel::Result<()> {
    let lee = create!(User::factory() {
        name: "Lee Farrow",
        email: "lee@example.test",
        username: "lee_farrow",
        shares_stash: false,
    })
    .await?;
    befriend(&lee, demo).await?;

    added(&lee, &named("Ninth Fence").await?, &NewBottles::default()).await?;
    shelf::put_on_wishlist(&lee, named("Lantern Moth Barrel Proof").await?.id, None).await?;
    Ok(())
}

async fn befriend(asker: &User, other: &User) -> laravel::Result<()> {
    let (low, high) = Friendship::pair(asker.id, other.id);
    create!(Friendship {
        low_user_id: low,
        high_user_id: high,
        asked_by: asker.id,
        state: FriendshipState::Accepted,
    })
    .await?;
    Ok(())
}

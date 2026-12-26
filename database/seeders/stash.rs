use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::time::civil::{Date, date};

use crate::models::{BottleStatus, FlavorTag, Product, Release, Tasting, User};
use crate::stash::{NewBottles, bottles, shelf};

/// The demo person's shelf, with every state and every bottle status. `demo2`'s stays empty.
pub async fn seed() -> laravel::Result<()> {
    let demo = User::query()
        .filter(User::email.eq("demo@example.test"))
        .first_or_fail()
        .await?;

    several_of_one_release(&demo).await?;
    finished_but_one_left(&demo).await?;

    let sealed = named("Ninth Fence").await?;
    bottles::add(&demo, sealed.id, &NewBottles::default()).await?;

    let last_one = named("Tin Rooster").await?;
    let gift = NewBottles {
        price: Some(Decimal::from(0)),
        purchase_date: Some(date(2025, 12, 24)),
        ..NewBottles::default()
    };
    for bottle in added(&demo, &last_one, &gift).await? {
        bottles::finish(&demo, bottle, BottleStatus::Sealed, date(2026, 2, 14)).await?;
    }

    let tasted = named("Salt Owl High Rye").await?;
    shelf::mark_tasted(&demo, tasted.id, None).await?;
    rate(&demo, &tasted, date(2026, 5, 2), "2.5", &["Rye spice", "Mint"]).await?;

    for name in ["Marble Goose Last Winter", "Crooked Ladder Top Rung"] {
        shelf::put_on_wishlist(&demo, named(name).await?.id, None).await?;
    }
    Ok(())
}

async fn several_of_one_release(demo: &User) -> laravel::Result<()> {
    let product = named("Lantern Moth Barrel Proof").await?;
    let release = product.releases().filter(Release::label.eq("Batch A124"));
    let new = NewBottles {
        release_id: Some(release.first_or_fail().await?.id),
        count: 3,
        price: Some("89.99".parse()?),
        store: Some("Corner Shop".to_owned()),
        purchase_date: Some(date(2026, 3, 7)),
        ..NewBottles::default()
    };
    if let Some(first) = added(demo, &product, &new).await?.first() {
        bottles::open(demo, *first, date(2026, 3, 8)).await?;
    }
    rate(demo, &product, date(2026, 3, 8), "4", &["Caramel", "Oak"]).await?;
    rate(
        demo,
        &product,
        date(2026, 6, 20),
        "4.5",
        &["Caramel", "Cherry", "Leather"],
    )
    .await
}

async fn finished_but_one_left(demo: &User) -> laravel::Result<()> {
    let product = named("Paper Heron").await?;
    let new = NewBottles {
        count: 2,
        price: Some(Decimal::from(24)),
        purchase_date: Some(date(2025, 9, 1)),
        size_ml: 1000,
        ..NewBottles::default()
    };
    let ids = added(demo, &product, &new).await?;
    for id in &ids {
        bottles::open(demo, *id, date(2025, 9, 5)).await?;
    }
    if let Some(first) = ids.first() {
        bottles::finish(demo, *first, BottleStatus::Open, date(2026, 1, 30)).await?;
    }
    rate(demo, &product, date(2025, 9, 5), "3.5", &["Vanilla"]).await
}

async fn named(name: &str) -> laravel::Result<Product> {
    Product::query().filter(Product::name.eq(name)).first_or_fail().await
}

/// The new bottles' ids.
async fn added(demo: &User, product: &Product, new: &NewBottles) -> laravel::Result<Vec<u64>> {
    let added = bottles::add(demo, product.id, new).await?;
    Ok(added.map_or_else(Vec::new, |added| added.bottles.iter().map(|bottle| bottle.id).collect()))
}

async fn rate(demo: &User, product: &Product, tasted_on: Date, stars: &str, tags: &[&str]) -> laravel::Result<()> {
    let tasting = create!(Tasting {
        user: demo,
        product: product,
        tasted_on: tasted_on,
        stars: stars.parse::<Decimal>()?,
    })
    .await?;
    let tags = FlavorTag::query()
        .filter(FlavorTag::name.is_in(tags.iter().copied()))
        .get()
        .await?;
    tasting.flavor_tags().attach(&tags).await
}

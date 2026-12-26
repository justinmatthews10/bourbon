mod common;

use app::models::{Bottle, FlavorTag, Product, Release, ShelfEntry, Tasting, User};
use app::stash::{NewBottles, shelf};
use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::prelude::*;

use common::{PASSWORD, add_bottles, user_with_password};

/// Photos and their files join this with story 2.6 (`story_0_3_deletes_everything_incl_r2`).
#[laravel::test]
async fn story_0_3_deletes_shelf_bottles_and_tastings(app: Application) -> laravel::Result<()> {
    let person = user_with_password("sam@example.test").await?;
    let friend = User::factory().create().await?;
    let product = Product::factory().approved().create().await?;
    let wanted = Product::factory().approved().create().await?;
    let release = create!(Release::factory() { product: &product }).await?;
    let tag = FlavorTag::query().first_or_fail().await?;
    for owner in [&person, &friend] {
        let new = NewBottles {
            release_id: Some(release.id),
            count: 2,
            ..NewBottles::default()
        };
        add_bottles(owner, &product, &new).await?;
        shelf::put_on_wishlist(owner, wanted.id, None).await?;
        let tasting = create!(Tasting::factory() { user: owner, product: &product, release: &release }).await?;
        tasting.flavor_tags().attach(&tag).await?;
    }

    app.post("/profile/delete")
        .acting_as(&person)
        .form([("shown_email", person.email.as_str()), ("password", PASSWORD)])
        .await
        .assert_redirect_to("/login");

    assert!(User::find(person.id).await?.is_none());
    let left = (
        ShelfEntry::query().pluck(ShelfEntry::user_id).await?,
        Bottle::query().pluck(Bottle::user_id).await?,
        Tasting::query().pluck(Tasting::user_id).await?,
    );
    let friends = friend.id;
    assert_eq!(left, (vec![friends; 2], vec![friends; 2], vec![friends]));
    assert_eq!(db::table("tasting_flavor_tags").count().await?, 1);
    assert!(Product::find(product.id).await?.is_some() && Release::find(release.id).await?.is_some());
    Ok(())
}

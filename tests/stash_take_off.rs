mod common;

use app::models::BottleStatus::Sealed;
use app::models::ShelfState::{Owned, Tasted, Wishlist};
use app::models::{Tasting, User};
use app::stash::bottles;
use app::stash::shelf::{self, TakenOff};
use app::stash::tastings::{self, TastingForm};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::civil::{Date, date};

use common::{add_one, person_and_bourbon, put_on_shelf, remove, shelf_state};

const DAY: Date = date(2026, 4, 2);

#[laravel::test]
async fn story_2_8_take_a_bourbon_off_the_shelf(_app: Application) -> laravel::Result<()> {
    for state in [Tasted, Wishlist] {
        let (person, product) = person_and_bourbon().await?;
        put_on_shelf(&person, &product, Some(state)).await?;
        let friend = User::factory().create().await?;
        put_on_shelf(&friend, &product, Some(state)).await?;

        for wrong in [Owned, if state == Tasted { Wishlist } else { Tasted }] {
            assert_eq!(shelf::take_off(&person, product.id, wrong).await?, TakenOff::Changed);
        }
        // The second time is a double tap.
        for _ in 0..2 {
            assert_eq!(shelf::take_off(&person, product.id, state).await?, TakenOff::Gone);
            assert_eq!(shelf_state(&person, &product).await?, None);
        }
        assert_eq!(shelf_state(&friend, &product).await?, Some(state));
    }
    Ok(())
}

#[laravel::test]
async fn story_2_8_bottles_and_tastings_are_never_taken_off_along_with_it(_app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let bottle = add_one(&person, &product).await?;
    assert_eq!(shelf::take_off(&person, product.id, Owned).await?, TakenOff::HasHistory);
    bottles::finish(&person, bottle.id, Sealed, DAY).await?;
    assert_eq!(
        shelf::take_off(&person, product.id, Tasted).await?,
        TakenOff::HasHistory
    );
    shelf::put_on_wishlist(&person, product.id, Some(Tasted)).await?;
    for _ in 0..2 {
        assert_eq!(
            shelf::take_off(&person, product.id, Wishlist).await?,
            TakenOff::NowTasted
        );
        assert_eq!(shelf_state(&person, &product).await?, Some(Tasted));
    }
    assert_eq!(person.bottles().count().await?, 1);

    let (person, product) = person_and_bourbon().await?;
    create!(Tasting::factory() { user: &person, product: &product }).await?;
    shelf::settle(&person, product.id).await?;
    assert_eq!(
        shelf::take_off(&person, product.id, Tasted).await?,
        TakenOff::HasHistory
    );
    shelf::put_on_wishlist(&person, product.id, Some(Tasted)).await?;
    assert_eq!(
        shelf::take_off(&person, product.id, Wishlist).await?,
        TakenOff::NowTasted
    );
    assert_eq!(person.tastings().count().await?, 1);
    Ok(())
}

/// A bottle and a rating of the same bourbon, both added by mistake.
#[laravel::test]
async fn stories_2_8_and_3_4_removing_the_bottle_and_then_the_tasting(_app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let bottle = add_one(&person, &product).await?;
    let form = TastingForm {
        stars: "3.5".parse()?,
        tasted_on: DAY,
        release_id: None,
        nose: None,
        palate: None,
        finish: None,
        flavor_tags: Vec::new(),
    };
    tastings::rate(&person, product.id, &form, 0).await?;
    let tasting = person.tastings().first_or_fail().await?;

    assert_eq!(remove(&person, &bottle).await?, Some(Tasted));
    assert_eq!(
        shelf::take_off(&person, product.id, Tasted).await?,
        TakenOff::HasHistory
    );

    tastings::remove(&person, tasting.id, Some(tasting.updated_at)).await?;
    assert_eq!(person.tastings().count().await?, 0);
    assert_eq!(shelf_state(&person, &product).await?, Some(Tasted));
    assert_eq!(shelf::take_off(&person, product.id, Tasted).await?, TakenOff::Gone);
    assert_eq!(shelf_state(&person, &product).await?, None);
    Ok(())
}

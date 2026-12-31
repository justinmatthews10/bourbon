mod common;

use app::models::BottleStatus::{Finished, Open, Sealed};
use app::models::ShelfState::{Owned, Tasted, Wishlist};
use app::models::{Bottle, Release, Tasting, User};
use app::stash::bottles::{self, Changes};
use app::stash::{NewBottles, dates, shelf};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::civil::{Date, date};
use laravel::validation::InvalidInput;

use common::{add_one, assert_not_found, assert_refused, person_and_bourbon, put_on_shelf, remove, shelf_state};

const DAY: Date = date(2026, 4, 2);

fn unchanged(bottle: &Bottle) -> Changes {
    Changes {
        details: NewBottles {
            release_id: bottle.release_id,
            price: bottle.price.clone(),
            store: bottle.store.clone(),
            purchase_date: bottle.purchase_date,
            size_ml: bottle.size_ml,
            ..NewBottles::default()
        },
        own_value: bottle.own_value.clone(),
        opened_on: bottle.opened_on,
        finished_on: bottle.finished_on,
    }
}

#[laravel::test]
async fn story_2_8_removing_the_last_bottle_restores_the_state(_app: Application) -> laravel::Result<()> {
    for before in [None, Some(Tasted), Some(Wishlist)] {
        let (person, product) = person_and_bourbon().await?;
        put_on_shelf(&person, &product, before).await?;
        let first = add_one(&person, &product).await?;
        let second = add_one(&person, &product).await?;

        assert_eq!(remove(&person, &first).await?, Some(Owned), "{before:?}");
        assert_eq!(remove(&person, &second).await?, before, "{before:?}");
        assert_eq!(shelf_state(&person, &product).await?, before);
        assert_eq!(person.bottles().count().await?, 0);
    }
    Ok(())
}

/// Finishing and undoing in between doesn't make it forget.
#[laravel::test]
async fn story_2_8_a_bottle_finished_by_mistake_restores_the_state_too(_app: Application) -> laravel::Result<()> {
    for before in [None, Some(Wishlist)] {
        let (person, product) = person_and_bourbon().await?;
        put_on_shelf(&person, &product, before).await?;
        let bottle = add_one(&person, &product).await?;
        bottles::finish(&person, bottle.id, Sealed, DAY).await?;
        assert_eq!(shelf_state(&person, &product).await?, Some(Tasted));
        bottles::undo(&person, bottle.id, Finished).await?;
        bottles::finish(&person, bottle.id, Sealed, DAY).await?;

        assert_eq!(remove(&person, &bottle).await?, before);
        assert_eq!(shelf_state(&person, &product).await?, before);
    }
    Ok(())
}

#[laravel::test]
async fn story_2_8_a_finished_bottle_or_tasting_that_is_left_makes_it_tasted(_app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    put_on_shelf(&person, &product, Some(Wishlist)).await?;
    let finished = add_one(&person, &product).await?;
    bottles::finish(&person, finished.id, Sealed, DAY).await?;
    let sealed = add_one(&person, &product).await?;
    assert_eq!(remove(&person, &sealed).await?, Some(Tasted));
    assert_eq!(remove(&person, &finished).await?, Some(Wishlist));

    let (person, product) = person_and_bourbon().await?;
    let bottle = add_one(&person, &product).await?;
    let tasting = create!(Tasting::factory() { user: &person, product: &product }).await?;
    // Someone else's tasting doesn't count.
    create!(Tasting::factory() { product: &product }).await?;
    assert_eq!(remove(&person, &bottle).await?, Some(Tasted));

    // From here on, being tasted is how it was before the next bottle.
    tasting.delete().await?;
    let bottle = add_one(&person, &product).await?;
    assert_eq!(remove(&person, &bottle).await?, Some(Tasted));
    Ok(())
}

/// Rating a bourbon doesn't end the search for it, so a bottle added by mistake doesn't either.
#[laravel::test]
async fn story_2_8_a_rated_bourbon_goes_back_to_the_wishlist(_app: Application) -> laravel::Result<()> {
    for rated_first in [true, false] {
        let (person, product) = person_and_bourbon().await?;
        put_on_shelf(&person, &product, Some(Wishlist)).await?;
        let rate = async || create!(Tasting::factory() { user: &person, product: &product }).await;
        if rated_first {
            rate().await?;
        }
        let mistake = add_one(&person, &product).await?;
        let finished = add_one(&person, &product).await?;
        if !rated_first {
            rate().await?;
        }
        bottles::finish(&person, finished.id, Sealed, DAY).await?;

        assert_eq!(
            remove(&person, &mistake).await?,
            Some(Tasted),
            "a finished bottle is left"
        );
        assert_eq!(remove(&person, &finished).await?, Some(Wishlist));
        assert_eq!(shelf_state(&person, &product).await?, Some(Wishlist));
        assert_eq!(person.tastings().count().await?, 1);
    }
    Ok(())
}

#[laravel::test]
async fn story_2_8_a_state_chosen_by_hand_stays_when_an_old_bottle_is_removed(
    _app: Application,
) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let bottle = add_one(&person, &product).await?;
    bottles::finish(&person, bottle.id, Sealed, DAY).await?;
    shelf::put_on_wishlist(&person, product.id, Some(Tasted)).await?;

    assert_eq!(remove(&person, &bottle).await?, Some(Wishlist));
    Ok(())
}

#[laravel::test]
async fn story_2_8_edit_changes_everything_but_the_status(_app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let release = create!(Release::factory() { product: &product }).await?;
    let bottle = add_one(&person, &product).await?;
    bottles::open(&person, bottle.id, DAY).await?;
    bottles::finish(&person, bottle.id, Open, DAY).await?;
    let bottle = Bottle::find_or_fail(bottle.id).await?;
    let changes = Changes {
        details: NewBottles {
            release_id: Some(release.id),
            price: Some("0".parse()?),
            store: Some("Corner Shop".to_owned()),
            purchase_date: Some(date(2026, 3, 1)),
            size_ml: 375,
            ..NewBottles::default()
        },
        own_value: None,
        opened_on: Some(date(2026, 3, 1)),
        finished_on: Some(date(2026, 3, 1)),
    };

    assert!(
        bottles::change(&person, bottle.id, Some(bottle.updated_at), &changes)
            .await?
            .is_some()
    );

    let now = Bottle::find_or_fail(bottle.id).await?;
    assert_eq!(
        (now.status, now.release_id, now.size_ml),
        (Finished, Some(release.id), 375)
    );
    assert_eq!(
        (now.price, now.store.as_deref()),
        (Some("0".parse()?), Some("Corner Shop"))
    );
    let day = Some(date(2026, 3, 1));
    assert_eq!((now.purchase_date, now.opened_on, now.finished_on), (day, day, day));

    // Sending the same form again is fine. A different one from the same old page isn't.
    assert!(
        bottles::change(&person, bottle.id, Some(bottle.updated_at), &changes)
            .await?
            .is_some()
    );
    let other = unchanged(&bottle);
    assert!(
        bottles::change(&person, bottle.id, Some(bottle.updated_at), &other)
            .await?
            .is_none()
    );
    assert!(bottles::change(&person, bottle.id, None, &other).await?.is_none());
    assert!(
        bottles::remove(&person, bottle.id, Some(bottle.updated_at))
            .await?
            .is_none()
    );
    assert!(bottles::remove(&person, bottle.id, None).await?.is_none());
    assert_eq!(Bottle::find_or_fail(bottle.id).await?.size_ml, 375);
    Ok(())
}

#[laravel::test]
async fn story_2_8_edit_keeps_date_rules(_app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let bottle = add_one(&person, &product).await?;
    let (early, late) = (date(2026, 3, 1), date(2026, 3, 9));
    let tomorrow = laravel::now().plus(48.hours()).date();
    assert!(dates::problem(tomorrow).is_some());
    let change = async |bought, opened_on, finished_on| {
        let bottle = Bottle::find_or_fail(bottle.id).await?;
        let mut changes = unchanged(&bottle);
        changes.details.purchase_date = bought;
        (changes.opened_on, changes.finished_on) = (opened_on, finished_on);
        bottles::change(&person, bottle.id, Some(bottle.updated_at), &changes).await
    };
    let future = "That date's in the future. Pick today or earlier.";

    assert_refused(change(Some(tomorrow), None, None).await, "purchase_date", future);
    // A sealed bottle has no other dates, whatever is sent.
    change(Some(DAY), Some(early), Some(early)).await?;
    let sealed = Bottle::find_or_fail(bottle.id).await?;
    assert_eq!(
        (sealed.purchase_date, sealed.opened_on, sealed.finished_on),
        (Some(DAY), None, None)
    );

    bottles::open(&person, bottle.id, DAY).await?;
    for (bought, opened, message) in [
        (
            Some(late),
            Some(early),
            "The opened date can't be before the purchase date.",
        ),
        (None, Some(tomorrow), future),
        (None, None, "Enter the day you opened it."),
    ] {
        assert_refused(change(bought, opened, None).await, "opened_on", message);
    }
    change(Some(early), Some(early), Some(late)).await?;
    assert_eq!(Bottle::find_or_fail(bottle.id).await?.finished_on, None);

    bottles::finish(&person, bottle.id, Open, DAY).await?;
    for (bought, opened, finished, message) in [
        (
            None,
            Some(late),
            Some(early),
            "The finished date can't be before the opened date.",
        ),
        (
            Some(late),
            None,
            Some(early),
            "The finished date can't be before the purchase date.",
        ),
        (None, None, Some(tomorrow), future),
        (None, None, None, "Enter the day you finished it."),
    ] {
        assert_refused(change(bought, opened, finished).await, "finished_on", message);
    }
    // It turns out it was never opened.
    change(None, None, Some(late)).await?;
    bottles::undo(&person, bottle.id, Finished).await?;
    assert_eq!(Bottle::find_or_fail(bottle.id).await?.status, Sealed);
    Ok(())
}

#[laravel::test]
async fn story_2_8_edit_says_everything_that_is_wrong_at_once(_app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let bottle = add_one(&person, &product).await?;
    let elsewhere = Release::factory().create().await?;
    let mut changes = unchanged(&bottle);
    changes.details.release_id = Some(elsewhere.id);
    assert_refused(
        bottles::change(&person, bottle.id, Some(bottle.updated_at), &changes).await,
        "release_id",
        "Choose a release from the list, or none.",
    );
    changes.details.size_ml = 751;
    assert_refused(
        bottles::change(&person, bottle.id, Some(bottle.updated_at), &changes).await,
        "size_ml",
        "Choose a size from the list.",
    );

    bottles::finish(&person, bottle.id, Sealed, DAY).await?;
    let bottle = Bottle::find_or_fail(bottle.id).await?;
    let mut changes = unchanged(&bottle);
    changes.details.purchase_date = Some(date(26, 1, 1));
    changes.finished_on = None;
    let refused = bottles::change(&person, bottle.id, Some(bottle.updated_at), &changes).await;
    let error = refused.err();
    let problems = error.as_ref().and_then(|error| error.downcast_ref::<InvalidInput>());
    let expected = InvalidInput::new()
        .with("purchase_date", "Check the year of that date.")
        .with("finished_on", "Enter the day you finished it.");
    assert_eq!(problems.map(InvalidInput::errors), Some(expected.errors()));
    Ok(())
}

#[laravel::test]
async fn sec_someone_elses_bottle_cannot_be_changed_or_removed(_app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let bottle = add_one(&person, &product).await?;
    let stranger = User::factory().create().await?;

    let shown = Some(bottle.updated_at);
    assert_not_found(bottles::change(&stranger, bottle.id, shown, &unchanged(&bottle)).await);
    assert_not_found(bottles::remove(&stranger, bottle.id, shown).await);
    assert_eq!(shelf_state(&person, &product).await?, Some(Owned));
    Ok(())
}

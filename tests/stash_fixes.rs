mod common;

use app::models::BottleStatus::{Finished, Open, Sealed};
use app::models::ShelfState::{Owned, Tasted, Wishlist};
use app::models::{Bottle, Product, Release, ShelfState, Tasting, User};
use app::stash::bottles::{self, Changes};
use app::stash::shelf::{self, TakenOff};
use app::stash::tastings::{self, TastingForm};
use app::stash::{NewBottles, dates};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::civil::{Date, date};
use laravel::validation::InvalidInput;

use common::{add_bottles, assert_not_found, assert_refused, shelf_state};

const DAY: Date = date(2026, 4, 2);

async fn person_and_bourbon() -> laravel::Result<(User, Product)> {
    let person = User::factory().create().await?;
    let product = Product::factory().approved().create().await?;
    Ok((person, product))
}

async fn put_on_shelf(person: &User, product: &Product, state: Option<ShelfState>) -> laravel::Result<()> {
    match state {
        Some(Wishlist) => shelf::put_on_wishlist(person, product.id, None).await.map(drop),
        Some(Tasted) => shelf::mark_tasted(person, product.id, None).await.map(drop),
        Some(Owned) => add_one(person, product).await.map(drop),
        None => Ok(()),
    }
}

async fn add_one(person: &User, product: &Product) -> laravel::Result<Bottle> {
    Ok(add_bottles(person, product, &NewBottles::default()).await?.remove(0))
}

/// Removes the bottle from a page that shows it as it is now.
async fn remove(person: &User, bottle: &Bottle) -> laravel::Result<Option<ShelfState>> {
    let shown = Bottle::find_or_fail(bottle.id).await?.updated_at;
    let removed = bottles::remove(person, bottle.id, Some(shown)).await?;
    let removed = removed.ok_or_else(|| laravel::Error::msg("nothing was removed"))?;
    assert_eq!(removed.product_id, bottle.product_id);
    Ok(removed.state)
}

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

#[laravel::test]
async fn story_2_1_the_same_form_sent_twice_adds_its_bottles_once(_app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    add_one(&User::factory().create().await?, &product).await?;
    let mut form = NewBottles {
        count: 2,
        shown_newest: Some(bottles::newest(&person, product.id).await?),
        ..NewBottles::default()
    };
    assert_eq!(form.shown_newest, Some(0));

    assert_eq!(add_bottles(&person, &product, &form).await?.len(), 2);
    assert_eq!(add_bottles(&person, &product, &form).await?.len(), 0);
    assert_eq!(person.bottles().count().await?, 2);

    form.shown_newest = Some(bottles::newest(&person, product.id).await?);
    assert_eq!(add_bottles(&person, &product, &form).await?.len(), 2);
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

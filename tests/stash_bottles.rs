mod common;

use app::models::BottleStatus::{Finished, Open, Sealed};
use app::models::{Bottle, BottleStatus, Product, ShelfState, User};
use app::stash::{NewBottles, bottles};
use laravel::prelude::*;
use laravel::time::ZonedDateTime;
use laravel::time::civil::{Date, date};

use common::{add_bottles, assert_not_found, assert_refused, shelf_state};

const FUTURE: &str = "That date's in the future. Pick today or earlier.";
const TODAY: Date = date(2026, 5, 20);

/// The last second in which it's `TODAY` or earlier everywhere on earth.
fn stop_the_clock(app: &Application) -> laravel::Result<()> {
    let now: ZonedDateTime = "2026-05-20T09:59:59Z[UTC]".parse()?;
    app.travel_to(now);
    Ok(())
}

/// One sealed bottle, bought on May 10.
async fn bought() -> laravel::Result<(User, Product, Bottle)> {
    let person = User::factory().create().await?;
    let product = Product::factory().approved().create().await?;
    let new = NewBottles {
        purchase_date: Some(date(2026, 5, 10)),
        ..NewBottles::default()
    };
    let bottle = add_bottles(&person, &product, &new).await?.remove(0);
    Ok((person, product, bottle))
}

async fn assert_is(
    bottle: &Bottle,
    status: BottleStatus,
    opened: Option<Date>,
    finished: Option<Date>,
) -> laravel::Result<()> {
    let now = Bottle::find_or_fail(bottle.id).await?;
    assert_eq!((now.status, now.opened_on, now.finished_on), (status, opened, finished));
    Ok(())
}

#[laravel::test]
async fn story_2_7_open_a_sealed_bottle(app: Application) -> laravel::Result<()> {
    stop_the_clock(&app)?;
    let (person, product, bottle) = bought().await?;

    let opened = bottles::open(&person, bottle.id, TODAY).await?;

    assert_eq!(opened.map(|bottle| bottle.status), Some(Open));
    assert_is(&bottle, Open, Some(TODAY), None).await?;
    assert_eq!(shelf_state(&person, &product).await?, Some(ShelfState::Owned));
    Ok(())
}

#[laravel::test]
async fn story_2_7_finish_an_open_bottle(app: Application) -> laravel::Result<()> {
    stop_the_clock(&app)?;
    let (person, _, bottle) = bought().await?;
    bottles::open(&person, bottle.id, date(2026, 5, 12)).await?;

    // The same day counts as "on or after".
    let finished = bottles::finish(&person, bottle.id, Open, date(2026, 5, 12)).await?;

    assert!(finished.is_some_and(|finished| finished.was_last && finished.bottle.status == Finished));
    assert_is(&bottle, Finished, Some(date(2026, 5, 12)), Some(date(2026, 5, 12))).await
}

#[laravel::test]
async fn story_2_7_finish_a_sealed_bottle_that_was_given_away(app: Application) -> laravel::Result<()> {
    stop_the_clock(&app)?;
    let (person, _, bottle) = bought().await?;

    bottles::finish(&person, bottle.id, Sealed, date(2026, 5, 10)).await?;

    assert_is(&bottle, Finished, None, Some(date(2026, 5, 10))).await
}

/// A double tap: the second answer is the same as the first, so it still offers Undo.
#[laravel::test]
async fn story_2_7_finishing_twice_on_the_same_day_counts_once(app: Application) -> laravel::Result<()> {
    stop_the_clock(&app)?;
    let (person, product, bottle) = bought().await?;

    for _ in 0..2 {
        let finished = bottles::finish(&person, bottle.id, Sealed, TODAY).await?;
        assert!(finished.is_some_and(|finished| finished.was_last && finished.bottle.finished_on == Some(TODAY)));
        assert_is(&bottle, Finished, None, Some(TODAY)).await?;
    }
    assert!(
        bottles::finish(&person, bottle.id, Sealed, date(2026, 5, 19))
            .await?
            .is_none()
    );
    assert_eq!(shelf_state(&person, &product).await?, Some(ShelfState::Tasted));
    Ok(())
}

#[laravel::test]
async fn story_2_7_undo_goes_back_one_step(app: Application) -> laravel::Result<()> {
    stop_the_clock(&app)?;
    let (person, _, bottle) = bought().await?;
    bottles::open(&person, bottle.id, TODAY).await?;
    bottles::finish(&person, bottle.id, Open, TODAY).await?;

    let undone = bottles::undo(&person, bottle.id, Finished).await?;
    assert_eq!(undone.map(|bottle| bottle.status), Some(Open));
    assert_is(&bottle, Open, Some(TODAY), None).await?;

    bottles::undo(&person, bottle.id, Open).await?;
    assert_is(&bottle, Sealed, None, None).await?;

    bottles::finish(&person, bottle.id, Sealed, TODAY).await?;
    bottles::undo(&person, bottle.id, Finished).await?;
    assert_is(&bottle, Sealed, None, None).await
}

/// What an old tab sends: the bottle has moved on since that page was opened.
#[laravel::test]
async fn story_2_7_a_move_from_an_old_page_changes_nothing(app: Application) -> laravel::Result<()> {
    stop_the_clock(&app)?;
    let (person, _, bottle) = bought().await?;

    assert!(bottles::undo(&person, bottle.id, Sealed).await?.is_none());
    assert!(bottles::undo(&person, bottle.id, Open).await?.is_none());
    assert!(bottles::finish(&person, bottle.id, Open, TODAY).await?.is_none());
    assert_is(&bottle, Sealed, None, None).await?;

    bottles::open(&person, bottle.id, date(2026, 5, 12)).await?;
    assert!(bottles::open(&person, bottle.id, TODAY).await?.is_none());
    assert!(bottles::finish(&person, bottle.id, Sealed, TODAY).await?.is_none());
    assert!(bottles::undo(&person, bottle.id, Finished).await?.is_none());
    assert_is(&bottle, Open, Some(date(2026, 5, 12)), None).await?;

    bottles::finish(&person, bottle.id, Open, date(2026, 5, 13)).await?;
    assert!(bottles::finish(&person, bottle.id, Finished, TODAY).await?.is_none());
    assert!(bottles::open(&person, bottle.id, TODAY).await?.is_none());
    assert_is(&bottle, Finished, Some(date(2026, 5, 12)), Some(date(2026, 5, 13))).await
}

#[laravel::test]
async fn story_2_7_dates_out_of_order_are_refused(app: Application) -> laravel::Result<()> {
    stop_the_clock(&app)?;
    let (person, _, bottle) = bought().await?;
    let day_before = date(2026, 5, 9);

    assert_refused(
        bottles::open(&person, bottle.id, day_before).await,
        "opened_on",
        "The opened date can't be before the purchase date.",
    );
    assert_refused(
        bottles::finish(&person, bottle.id, Sealed, day_before).await,
        "finished_on",
        "The finished date can't be before the purchase date.",
    );
    assert_is(&bottle, Sealed, None, None).await?;

    // The day it was bought is fine.
    bottles::open(&person, bottle.id, date(2026, 5, 10)).await?;
    bottles::undo(&person, bottle.id, Open).await?;
    bottles::open(&person, bottle.id, date(2026, 5, 15)).await?;
    assert_refused(
        bottles::finish(&person, bottle.id, Open, date(2026, 5, 14)).await,
        "finished_on",
        "The finished date can't be before the opened date.",
    );
    assert_is(&bottle, Open, Some(date(2026, 5, 15)), None).await
}

#[laravel::test]
async fn story_2_7_a_future_date_is_refused(app: Application) -> laravel::Result<()> {
    stop_the_clock(&app)?;
    let (person, product, bottle) = bought().await?;
    let tomorrow = date(2026, 5, 21);
    let bought_on = |day| NewBottles {
        purchase_date: Some(day),
        ..NewBottles::default()
    };

    assert_refused(bottles::open(&person, bottle.id, tomorrow).await, "opened_on", FUTURE);
    assert_refused(
        bottles::finish(&person, bottle.id, Sealed, tomorrow).await,
        "finished_on",
        FUTURE,
    );
    assert_refused(
        bottles::add(&person, product.id, &bought_on(tomorrow)).await,
        "purchase_date",
        FUTURE,
    );
    bottles::add(&person, product.id, &bought_on(TODAY)).await?;

    // A second later it's the 21st where the day starts first.
    app.travel(1.second());
    bottles::add(&person, product.id, &bought_on(tomorrow)).await?;
    bottles::open(&person, bottle.id, tomorrow).await?;
    assert_is(&bottle, Open, Some(tomorrow), None).await
}

#[laravel::test]
async fn story_2_7_a_mistyped_year_is_refused(_app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let product = Product::factory().approved().create().await?;
    let bottle = add_bottles(&person, &product, &NewBottles::default()).await?.remove(0);

    for wrong in [date(26, 5, 1), date(-9999, 1, 1), date(1899, 12, 31)] {
        assert_refused(
            bottles::open(&person, bottle.id, wrong).await,
            "opened_on",
            "Check the year of that date.",
        );
    }
    bottles::open(&person, bottle.id, date(1900, 1, 1)).await?;
    assert_is(&bottle, Open, Some(date(1900, 1, 1)), None).await
}

#[laravel::test]
async fn story_2_7_finishing_the_last_bottle_moves_it_to_tasted(app: Application) -> laravel::Result<()> {
    stop_the_clock(&app)?;
    let (person, product, first) = bought().await?;
    let second = add_bottles(&person, &product, &NewBottles::default()).await?.remove(0);
    let other = Product::factory().approved().create().await?;
    add_bottles(&person, &other, &NewBottles::default()).await?;
    let friend = User::factory().create().await?;
    add_bottles(&friend, &product, &NewBottles::default()).await?;

    let finished = bottles::finish(&person, first.id, Sealed, TODAY).await?;
    assert!(finished.is_some_and(|finished| !finished.was_last));
    assert_eq!(shelf_state(&person, &product).await?, Some(ShelfState::Owned));

    let finished = bottles::finish(&person, second.id, Sealed, TODAY).await?;
    assert!(finished.is_some_and(|finished| finished.was_last));
    assert_eq!(shelf_state(&person, &product).await?, Some(ShelfState::Tasted));
    assert_eq!(
        person
            .bottles()
            .filter(Bottle::product_id.eq(product.id))
            .count()
            .await?,
        2
    );
    assert_eq!(shelf_state(&person, &other).await?, Some(ShelfState::Owned));
    assert_eq!(shelf_state(&friend, &product).await?, Some(ShelfState::Owned));

    bottles::undo(&person, second.id, Finished).await?;
    assert_eq!(shelf_state(&person, &product).await?, Some(ShelfState::Owned));

    bottles::finish(&person, second.id, Sealed, TODAY).await?;
    add_bottles(&person, &product, &NewBottles::default()).await?;
    assert_eq!(shelf_state(&person, &product).await?, Some(ShelfState::Owned));
    Ok(())
}

#[laravel::test]
async fn sec_someone_elses_bottle_is_not_found(app: Application) -> laravel::Result<()> {
    stop_the_clock(&app)?;
    let (_, _, bottle) = bought().await?;
    let stranger = User::factory().create().await?;

    assert_not_found(bottles::open(&stranger, bottle.id, TODAY).await);
    assert_not_found(bottles::finish(&stranger, bottle.id, Sealed, TODAY).await);
    assert_not_found(bottles::undo(&stranger, bottle.id, Sealed).await);
    assert_is(&bottle, Sealed, None, None).await?;
    assert_eq!(stranger.shelf_entries().count().await?, 0);
    Ok(())
}

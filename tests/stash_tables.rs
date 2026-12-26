use app::models::BottleStatus::{Finished, Open, Sealed};
use app::models::{
    Bottle, FlavorFamily, FlavorTag, Product, Release, ShelfEntry, ShelfSort, ShelfState, Tasting, User,
};
use laravel::db;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::{Date, date};

/// Whether the database itself refuses what `write` does, whatever the code in front of it checks.
async fn is_refused<T>(write: impl AsyncFnOnce() -> laravel::Result<T>) -> bool {
    // Inside its own transaction, because a refused statement ends the one it's in.
    let written = db::transaction(async |_| write().await).await;
    written.is_err_and(|error| db::is_check_violation(&error) || db::is_foreign_key_violation(&error))
}

#[laravel::test]
async fn story_2_7_the_database_checks_that_dates_fit_the_status(_app: Application) -> laravel::Result<()> {
    const DAY: Option<Date> = Some(date(2026, 3, 3));
    const EARLIER: Option<Date> = Some(date(2026, 3, 2));
    let refused = async |bought: Option<Date>, status, opened: Option<Date>, finished: Option<Date>| {
        is_refused(async || {
            create!(Bottle::factory() {
                purchase_date: bought,
                status: status,
                opened_on: opened,
                finished_on: finished
            })
            .await
        })
        .await
    };

    for (bought, status, opened, finished) in [
        (None, Sealed, DAY, None),
        (None, Sealed, None, DAY),
        (None, Open, None, None),
        (None, Open, DAY, DAY),
        (None, Finished, None, None),
        (None, Finished, DAY, None),
        (DAY, Open, EARLIER, None),
        (DAY, Finished, None, EARLIER),
        (None, Finished, DAY, EARLIER),
    ] {
        let case = format!("{bought:?} {status:?} {opened:?} {finished:?}");
        assert!(refused(bought, status, opened, finished).await, "{case}");
    }
    for (bought, status, opened, finished) in [
        (DAY, Sealed, None, None),
        (DAY, Open, DAY, None),
        (DAY, Finished, None, DAY),
        (DAY, Finished, DAY, DAY),
        (None, Finished, None, DAY),
    ] {
        let case = format!("{bought:?} {status:?} {opened:?} {finished:?}");
        assert!(!refused(bought, status, opened, finished).await, "{case}");
    }
    Ok(())
}

#[laravel::test]
async fn story_2_3_the_database_checks_price_and_size(_app: Application) -> laravel::Result<()> {
    assert!(is_refused(async || create!(Bottle::factory() { price: Decimal::from(-1) }).await).await);
    assert!(is_refused(async || create!(Bottle::factory() { size_ml: 751_i16 }).await).await);
    assert!(is_refused(async || create!(Bottle::factory() { store: " " }).await).await);
    let bottle = create!(Bottle::factory() { price: Decimal::from(0) }).await?;
    assert_eq!((bottle.size_ml, bottle.status), (750, Sealed));
    Ok(())
}

#[laravel::test]
async fn story_2_2_the_database_checks_whose_release_it_is(_app: Application) -> laravel::Result<()> {
    let elsewhere = Release::factory().create().await?;

    assert!(is_refused(async || create!(Bottle::factory() { release: &elsewhere }).await).await);
    assert!(is_refused(async || create!(Tasting::factory() { release: &elsewhere }).await).await);
    Ok(())
}

#[laravel::test]
async fn story_3_1_the_database_keeps_stars_in_halves(_app: Application) -> laravel::Result<()> {
    for wrong in ["0", "0.4", "1.2", "5.5"] {
        let stars: Decimal = wrong.parse()?;
        assert!(
            is_refused(async || create!(Tasting::factory() { stars: &stars }).await).await,
            "{wrong}"
        );
    }
    for half in 1..=10 {
        let stars = Decimal::from(half) / Decimal::from(2);
        create!(Tasting::factory() { stars: stars }).await?;
    }
    Ok(())
}

#[laravel::test]
async fn story_2_1_a_bourbon_is_on_a_shelf_once(_app: Application) -> laravel::Result<()> {
    let entry = ShelfEntry::factory().create().await?;

    let twice = db::transaction(async |_| {
        create!(ShelfEntry {
            user_id: entry.user_id,
            product_id: entry.product_id,
            state: ShelfState::Wishlist
        })
        .await
    })
    .await;

    assert!(twice.is_err_and(|error| db::is_unique_violation(&error)));
    Ok(())
}

#[laravel::test]
async fn story_3_2_flavor_tags_come_with_the_tables(_app: Application) -> laravel::Result<()> {
    use FlavorFamily::{Fruit, Grain, Other, Spice, Sweet, Wood};
    let tags = FlavorTag::query().order_by(FlavorTag::id).get().await?;

    assert_eq!(tags.len(), 31);
    assert_eq!((tags[0].name.as_str(), tags[0].family), ("Vanilla", Sweet));
    for family in [Sweet, Fruit, Spice, Wood, Grain, Other] {
        assert!(
            tags.iter().filter(|tag| tag.family == family).count() >= 3,
            "{family:?}"
        );
    }

    let tasting = Tasting::factory().create().await?;
    tasting.flavor_tags().sync([tags[0].id, tags[3].id]).await?;
    assert_eq!(tasting.flavor_tags().count().await?, 2);
    Ok(())
}

#[laravel::test]
async fn story_1_3_a_new_account_sorts_by_recently_added(_app: Application) -> laravel::Result<()> {
    assert_eq!(User::factory().create().await?.shelf_sort, ShelfSort::RecentlyAdded);
    Ok(())
}

#[laravel::test]
async fn story_1_1_the_demo_shelf_has_every_state_and_status(_app: Application) -> laravel::Result<()> {
    app::seeders::database().await?;
    let demo = User::first_where(User::email.eq("demo@example.test"))
        .await?
        .or_abort(404)?;

    for state in [ShelfState::Owned, ShelfState::Tasted, ShelfState::Wishlist] {
        let entries = demo.shelf_entries().filter(ShelfEntry::state.eq(state));
        assert!(entries.count().await? >= 2, "{state:?}");
    }
    for status in [Sealed, Open, Finished] {
        let bottles = demo.bottles().filter(Bottle::status.eq(status));
        assert!(bottles.exists().await?, "{status:?}");
    }
    assert!(demo.tastings().filter(Tasting::flavor_tags.exists()).count().await? >= 3);
    let second = User::first_where(User::email.eq("demo2@example.test"))
        .await?
        .or_abort(404)?;
    assert_eq!(second.shelf_entries().count().await?, 0);
    assert!(Product::query().count().await? > 20);
    Ok(())
}

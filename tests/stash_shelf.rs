mod common;

use app::models::{BottleStatus, Product, ProductStatus, Release, ShelfState, Tasting, User};
use app::stash::shelf::{self, Chosen};
use app::stash::{NewBottles, bottles};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::date;

use common::{add_bottles, add_one, assert_not_found, assert_refused, person_and_bourbon, shelf_state, suggested_by};

#[laravel::test]
async fn story_2_3_adding_three_makes_three_sealed_bottles_that_share_the_details(
    _app: Application,
) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let new = NewBottles {
        count: 3,
        price: Some("54.99".parse()?),
        store: Some("Corner Shop".to_owned()),
        purchase_date: Some(date(2026, 3, 7)),
        size_ml: 1000,
        ..NewBottles::default()
    };

    let added = add_bottles(&person, &product, &new).await?;
    bottles::open(&person, added[0].id, date(2026, 3, 8)).await?;

    let mut stored = person.bottles().get().await?;
    stored.sort_by_key(|bottle| bottle.id);
    let statuses: Vec<_> = stored.iter().map(|bottle| bottle.status).collect();
    assert_eq!(
        statuses,
        [BottleStatus::Open, BottleStatus::Sealed, BottleStatus::Sealed]
    );
    for bottle in stored {
        assert_eq!((bottle.product_id, bottle.release_id), (product.id, None));
        assert_eq!((bottle.price, bottle.store), (new.price.clone(), new.store.clone()));
        assert_eq!((bottle.purchase_date, bottle.size_ml), (new.purchase_date, 1000));
    }
    Ok(())
}

#[laravel::test]
async fn story_2_3_everything_but_the_bourbon_is_optional(_app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;

    let added = add_bottles(&person, &product, &NewBottles::default()).await?;

    assert_eq!(added.len(), 1);
    assert_eq!((&added[0].price, &added[0].store), (&None, &None));
    assert_eq!((added[0].purchase_date, added[0].size_ml), (None, 750));
    Ok(())
}

#[laravel::test]
async fn story_2_3_limits_are_checked(_app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let usual = NewBottles::default;
    let price = |price: &str| -> laravel::Result<NewBottles> {
        Ok(NewBottles {
            price: Some(price.parse()?),
            ..usual()
        })
    };
    let count = |count| NewBottles { count, ..usual() };
    let size = |size_ml| NewBottles { size_ml, ..usual() };
    let store = |store: String| NewBottles {
        store: Some(store),
        ..usual()
    };
    let wrong_count = "Enter a whole number from 1 to 24.";
    let wrong_price = "Enter an amount from 0 to 999,999.99, like 45.50.";
    let wrong_size = "Choose a size from the list.";

    for (wrong, field, message) in [
        (count(0), "count", wrong_count),
        (count(25), "count", wrong_count),
        (price("-0.01")?, "price", wrong_price),
        (price("1000000")?, "price", wrong_price),
        (price("9.999")?, "price", wrong_price),
        (size(0), "size_ml", wrong_size),
        (size(751), "size_ml", wrong_size),
        (store("x".repeat(256)), "store", "Use 255 characters or fewer."),
    ] {
        assert_refused(bottles::add(&person, product.id, &wrong).await, field, message);
    }
    assert_eq!(person.bottles().count().await?, 0);
    assert_eq!(shelf_state(&person, &product).await?, None);

    for right in [
        count(24),
        price("0")?,
        price("999999.99")?,
        size(375),
        size(700),
        size(1750),
        store("x".repeat(255)),
    ] {
        let added = add_bottles(&person, &product, &right).await?;
        assert_eq!(added.len(), usize::from(right.count));
        assert_eq!((&added[0].price, added[0].size_ml), (&right.price, right.size_ml));
    }
    Ok(())
}

#[laravel::test]
async fn story_2_2_a_release_must_be_one_of_the_bourbons_own(_app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let own = create!(Release::factory() { product: &product }).await?;
    let elsewhere = Release::factory().create().await?;
    let of_release = |id| NewBottles {
        release_id: Some(id),
        ..NewBottles::default()
    };

    for wrong in [elsewhere.id, 0] {
        assert_refused(
            bottles::add(&person, product.id, &of_release(wrong)).await,
            "release_id",
            "Choose a release from the list, or none.",
        );
    }
    let added = add_bottles(&person, &product, &of_release(own.id)).await?;
    assert_eq!(added[0].release_id, Some(own.id));
    Ok(())
}

#[laravel::test]
async fn story_2_4_adding_a_bottle_makes_it_owned_and_keeps_ratings(_app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    create!(Tasting::factory() { user: &person, product: &product }).await?;
    shelf::put_on_wishlist(&person, product.id, None).await?;

    let added = bottles::add(&person, product.id, &NewBottles::default()).await?;

    let before = added.and_then(|added| added.state_before);
    assert_eq!(before, Some(ShelfState::Wishlist));
    assert_eq!(shelf_state(&person, &product).await?, Some(ShelfState::Owned));
    assert_eq!(person.shelf_entries().count().await?, 1);
    assert_eq!(person.tastings().count().await?, 1);

    let again = bottles::add(&person, product.id, &NewBottles::default()).await?;
    assert_eq!(again.and_then(|added| added.state_before), Some(ShelfState::Owned));
    let other = Product::factory().approved().create().await?;
    let first = bottles::add(&person, other.id, &NewBottles::default()).await?;
    assert_eq!(first.map(|added| added.state_before), Some(None));
    Ok(())
}

#[laravel::test]
async fn story_2_1_wishlist_and_tasted_are_chosen_by_hand(_app: Application) -> laravel::Result<()> {
    use ShelfState::{Tasted, Wishlist};
    let (person, product) = person_and_bourbon().await?;

    // The second time is a double tap on the same button.
    for _ in 0..2 {
        let choice = shelf::put_on_wishlist(&person, product.id, None).await?;
        assert_eq!(choice, Chosen::Done);
        assert_eq!(shelf_state(&person, &product).await?, Some(Wishlist));
    }

    shelf::mark_tasted(&person, product.id, Some(Wishlist)).await?;
    assert_eq!(shelf_state(&person, &product).await?, Some(Tasted));
    shelf::put_on_wishlist(&person, product.id, Some(Tasted)).await?;
    assert_eq!(shelf_state(&person, &product).await?, Some(Wishlist));
    assert_eq!(person.shelf_entries().count().await?, 1);

    let other = Product::factory().approved().create().await?;
    shelf::mark_tasted(&person, other.id, None).await?;
    assert_eq!(shelf_state(&person, &other).await?, Some(Tasted));
    Ok(())
}

#[laravel::test]
async fn story_2_4_a_choice_from_an_old_page_changes_nothing(_app: Application) -> laravel::Result<()> {
    use ShelfState::{Owned, Tasted, Wishlist};
    let (person, product) = person_and_bourbon().await?;

    let choice = shelf::put_on_wishlist(&person, product.id, Some(Tasted)).await?;
    assert_eq!(choice, Chosen::Changed);
    assert_eq!(shelf_state(&person, &product).await?, None);

    shelf::mark_tasted(&person, product.id, None).await?;
    let choice = shelf::put_on_wishlist(&person, product.id, None).await?;
    assert_eq!(choice, Chosen::Changed);
    assert_eq!(shelf_state(&person, &product).await?, Some(Tasted));

    add_bottles(&person, &product, &NewBottles::default()).await?;
    let choice = shelf::put_on_wishlist(&person, product.id, Some(Tasted)).await?;
    assert_eq!(choice, Chosen::Changed);
    let choice = shelf::mark_tasted(&person, product.id, Some(Wishlist)).await?;
    assert_eq!(choice, Chosen::Changed);
    assert_eq!(shelf_state(&person, &product).await?, Some(Owned));
    Ok(())
}

#[laravel::test]
async fn story_2_4_an_unfinished_bottle_keeps_it_owned(_app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    let bottle = add_bottles(&person, &product, &NewBottles::default()).await?.remove(0);

    for status in [BottleStatus::Sealed, BottleStatus::Open] {
        if status == BottleStatus::Open {
            bottles::open(&person, bottle.id, date(2026, 1, 2)).await?;
        }
        for choice in [
            shelf::put_on_wishlist(&person, product.id, Some(ShelfState::Owned)).await?,
            shelf::mark_tasted(&person, product.id, Some(ShelfState::Owned)).await?,
        ] {
            assert_eq!(choice, Chosen::HasBottles);
        }
        assert_eq!(shelf_state(&person, &product).await?, Some(ShelfState::Owned));
    }

    bottles::finish(&person, bottle.id, BottleStatus::Open, date(2026, 1, 3)).await?;
    shelf::put_on_wishlist(&person, product.id, Some(ShelfState::Tasted)).await?;
    assert_eq!(shelf_state(&person, &product).await?, Some(ShelfState::Wishlist));
    Ok(())
}

/// The tastings pages call it after saving a rating.
#[laravel::test]
async fn story_3_1_settle_puts_a_bourbon_on_the_shelf_as_tasted(_app: Application) -> laravel::Result<()> {
    let (person, product) = person_and_bourbon().await?;
    assert_eq!(shelf::settle(&person, product.id).await?.state, ShelfState::Tasted);

    let wanted = Product::factory().approved().create().await?;
    shelf::put_on_wishlist(&person, wanted.id, None).await?;
    assert_eq!(shelf::settle(&person, wanted.id).await?.state, ShelfState::Wishlist);

    let owned = Product::factory().approved().create().await?;
    add_bottles(&person, &owned, &NewBottles::default()).await?;
    assert_eq!(shelf::settle(&person, owned.id).await?.state, ShelfState::Owned);
    Ok(())
}

#[laravel::test]
async fn sec_only_bourbons_the_person_can_see_go_on_the_shelf(_app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;
    let someone = User::factory().create().await?;

    for status in [ProductStatus::Draft, ProductStatus::Rejected] {
        let product = Product::factory().create().status(status).await?;
        suggested_by(&someone, &product).await?;

        assert_not_found(bottles::add(&person, product.id, &NewBottles::default()).await);
        assert_not_found(shelf::put_on_wishlist(&person, product.id, None).await);
        assert_not_found(shelf::mark_tasted(&person, product.id, None).await);
        assert_eq!(add_bottles(&someone, &product, &NewBottles::default()).await?.len(), 1);
    }
    assert_not_found(bottles::add(&person, 0, &NewBottles::default()).await);
    assert_eq!(
        person.shelf_entries().count().await? + person.bottles().count().await?,
        0
    );
    Ok(())
}

#[laravel::test]
async fn story_a_1_nothing_lands_on_a_merged_bourbon(_app: Application) -> laravel::Result<()> {
    let (person, kept) = person_and_bourbon().await?;
    let mut gone = create!(Product::factory() { proof: Decimal::from(95) }).await?;
    update!(gone {
        status: ProductStatus::Merged,
        merged_into: &kept
    })
    .await?;

    assert!(bottles::add(&person, gone.id, &NewBottles::default()).await?.is_none());
    let choice = shelf::put_on_wishlist(&person, gone.id, None).await?;
    assert_eq!(choice, Chosen::Changed);
    assert_eq!(
        person.shelf_entries().count().await? + person.bottles().count().await?,
        0
    );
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

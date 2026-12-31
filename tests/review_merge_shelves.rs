mod common;

use app::models::{Bottle, BottleStatus, Product, Release, ReleaseKind, ShelfState, Tasting, User};
use app::stash::{NewBottles, bottles};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use serde_json::json;

use common::{add_bottles, admin, put_on_shelf, shelf_state, stored, submit, version};

async fn two_bourbons() -> laravel::Result<(Product, Product)> {
    let from = Product::factory().approved().create().await?;
    let kept = Product::factory().approved().create().await?;
    Ok((from, kept))
}

async fn merge(app: &Application, from: &Product, kept: &Product) -> laravel::Result<()> {
    let form = json!({ "shown_version": version(from).await?, "shown_kept_version": version(kept).await? });
    let path = format!("/admin/catalog/{}/merge/{}", from.id, kept.id);
    submit(app, &admin().await?, "POST", &path, &form)
        .await
        .assert_redirect_to(format!("/admin/catalog/{}", kept.id));
    assert_eq!(stored(from).await?.merged_into_id, Some(kept.id));
    Ok(())
}

async fn release(product: &Product, kind: ReleaseKind, label: &str) -> laravel::Result<Release> {
    create!(Release::factory() { product: product, kind: kind, label: label }).await
}

#[laravel::test]
async fn story_a_1_merge_keeps_stronger_state(app: Application) -> laravel::Result<()> {
    use ShelfState::{Owned, Tasted, Wishlist};
    let (from, kept) = two_bourbons().await?;
    let mut people = Vec::new();
    // Every pair of states someone can have, and what they're left with.
    for (on_from, on_kept, expected) in [
        (Some(Owned), Some(Owned), Some(Owned)),
        (Some(Owned), Some(Tasted), Some(Owned)),
        (Some(Owned), Some(Wishlist), Some(Owned)),
        (Some(Tasted), Some(Owned), Some(Owned)),
        (Some(Tasted), Some(Tasted), Some(Tasted)),
        (Some(Tasted), Some(Wishlist), Some(Tasted)),
        (Some(Wishlist), Some(Owned), Some(Owned)),
        (Some(Wishlist), Some(Tasted), Some(Tasted)),
        (Some(Wishlist), Some(Wishlist), Some(Wishlist)),
        (Some(Owned), None, Some(Owned)),
        (Some(Tasted), None, Some(Tasted)),
        (Some(Wishlist), None, Some(Wishlist)),
        (None, Some(Tasted), Some(Tasted)),
        (None, None, None),
    ] {
        let person = User::factory().create().await?;
        put_on_shelf(&person, &from, on_from).await?;
        put_on_shelf(&person, &kept, on_kept).await?;
        people.push((person, on_from, on_kept, expected));
    }

    merge(&app, &from, &kept).await?;

    for (person, on_from, on_kept, expected) in people {
        let case = format!("{on_from:?} and {on_kept:?}");
        assert_eq!(shelf_state(&person, &kept).await?, expected, "{case}");
        assert_eq!(shelf_state(&person, &from).await?, None, "{case}");
    }
    Ok(())
}

#[laravel::test]
async fn story_a_1_merge_moves_bottles(app: Application) -> laravel::Result<()> {
    let (from, kept) = two_bourbons().await?;
    let (person, friend) = (User::factory().create().await?, User::factory().create().await?);
    let moved = release(&from, ReleaseKind::Batch, "Batch 1").await?;
    let dropped = release(&from, ReleaseKind::Year, "FALL").await?;
    let same = release(&kept, ReleaseKind::Year, "Fall").await?;
    // The same label, but another kind of release.
    release(&kept, ReleaseKind::Pick, "Fall").await?;

    let mut expected = Vec::new();
    for (release_id, after) in [
        (None, None),
        (Some(moved.id), Some(moved.id)),
        (Some(dropped.id), Some(same.id)),
    ] {
        let new = NewBottles {
            release_id,
            price: Some("41.50".parse()?),
            ..NewBottles::default()
        };
        let bottle = add_bottles(&person, &from, &new).await?.remove(0);
        let tasting = create!(Tasting::factory() { user: &person, product: &from, release_id: release_id }).await?;
        expected.push((bottle, tasting, after));
    }
    bottles::finish(&person, expected[0].0.id, BottleStatus::Sealed, date(2026, 2, 3)).await?;
    let own = add_bottles(&person, &kept, &NewBottles::default()).await?.remove(0);
    let friends = add_bottles(&friend, &from, &NewBottles::default()).await?.remove(0);

    merge(&app, &from, &kept).await?;

    for (bottle, tasting, release_id) in expected {
        let bottle = Bottle::find_or_fail(bottle.id).await?;
        assert_eq!((bottle.user_id, bottle.product_id), (person.id, kept.id));
        assert_eq!((bottle.release_id, bottle.price), (release_id, Some("41.50".parse()?)));
        let tasting = Tasting::find_or_fail(tasting.id).await?;
        assert_eq!((tasting.user_id, tasting.product_id), (person.id, kept.id));
        assert_eq!(tasting.release_id, release_id);
    }
    assert_eq!(person.bottles().count().await?, 4);
    let finished = person.bottles().filter(Bottle::status.eq(BottleStatus::Finished));
    assert_eq!(finished.count().await?, 1);
    assert_eq!(Bottle::find_or_fail(own.id).await?.product_id, kept.id);
    let friends = Bottle::find_or_fail(friends.id).await?;
    assert_eq!((friends.user_id, friends.product_id), (friend.id, kept.id));
    assert_eq!(shelf_state(&friend, &kept).await?, Some(ShelfState::Owned));
    Ok(())
}

/// Removing the bottles after a merge leaves the stronger of what the two were before them.
#[laravel::test]
async fn story_a_1_merge_remembers_how_it_was_before_the_bottles(app: Application) -> laravel::Result<()> {
    use ShelfState::{Tasted, Wishlist};
    let (from, kept) = two_bourbons().await?;
    let mut people = Vec::new();
    for (on_from, on_kept, bottle_on, expected) in [
        (Some(Wishlist), None, &from, Some(Wishlist)),
        (Some(Wishlist), None, &kept, Some(Wishlist)),
        (None, Some(Wishlist), &from, Some(Wishlist)),
        (Some(Tasted), Some(Wishlist), &from, Some(Tasted)),
        (Some(Tasted), Some(Wishlist), &kept, Some(Tasted)),
        (Some(Wishlist), Some(Tasted), &from, Some(Tasted)),
        (None, None, &from, None),
        (None, None, &kept, None),
    ] {
        for finish_it in [false, true] {
            let person = User::factory().create().await?;
            put_on_shelf(&person, &from, on_from).await?;
            put_on_shelf(&person, &kept, on_kept).await?;
            let bottle = add_bottles(&person, bottle_on, &NewBottles::default()).await?.remove(0);
            if finish_it {
                bottles::finish(&person, bottle.id, BottleStatus::Sealed, date(2026, 2, 3)).await?;
            }
            people.push((person, bottle.id, expected));
        }
    }
    let both = User::factory().create().await?;
    put_on_shelf(&both, &from, Some(ShelfState::Owned)).await?;
    put_on_shelf(&both, &kept, Some(ShelfState::Owned)).await?;

    merge(&app, &from, &kept).await?;

    for (index, (person, bottle_id, expected)) in people.into_iter().enumerate() {
        let shown = Bottle::find_or_fail(bottle_id).await?.updated_at;
        bottles::remove(&person, bottle_id, Some(shown)).await?;
        assert_eq!(shelf_state(&person, &kept).await?, expected, "case {index}");
    }
    let mine = both.bottles().get().await?;
    assert_eq!(mine.len(), 2);
    for bottle in mine {
        assert_eq!(shelf_state(&both, &kept).await?, Some(ShelfState::Owned));
        bottles::remove(&both, bottle.id, Some(bottle.updated_at)).await?;
    }
    assert_eq!(shelf_state(&both, &kept).await?, None);
    Ok(())
}

/// The state follows the bottles, whatever the two entries said.
#[laravel::test]
async fn story_a_1_merge_checks_states_against_the_bottles(app: Application) -> laravel::Result<()> {
    let (from, kept) = two_bourbons().await?;
    let person = User::factory().create().await?;
    put_on_shelf(&person, &from, Some(ShelfState::Owned)).await?;
    // As if something went wrong earlier: finished, but still marked Owned.
    update!(person.bottles() { status: BottleStatus::Finished, finished_on: date(2026, 1, 2) }).await?;

    merge(&app, &from, &kept).await?;

    assert_eq!(shelf_state(&person, &kept).await?, Some(ShelfState::Tasted));
    Ok(())
}

#[laravel::test]
async fn story_a_1_merges_in_a_row_keep_everything(app: Application) -> laravel::Result<()> {
    let (first, second) = two_bourbons().await?;
    let third = Product::factory().approved().create().await?;
    let person = User::factory().create().await?;
    for product in [&first, &second, &third] {
        put_on_shelf(&person, product, Some(ShelfState::Owned)).await?;
    }
    let bottle = person
        .bottles()
        .filter(Bottle::product_id.eq(first.id))
        .first_or_fail()
        .await?;

    merge(&app, &first, &second).await?;
    merge(&app, &second, &third).await?;

    assert_eq!(person.shelf_entries().count().await?, 1);
    let all = person.bottles().filter(Bottle::product_id.eq(third.id));
    assert_eq!(all.count().await?, 3);
    // A page from before both merges still works: it names the bottle, not the bourbon.
    let opened = bottles::open(&person, bottle.id, date(2026, 1, 2)).await?;
    assert_eq!(opened.map(|bottle| bottle.product_id), Some(third.id));
    Ok(())
}

#[laravel::test]
async fn story_a_1_merge_page_counts_the_people_it_affects(app: Application) -> laravel::Result<()> {
    let (from, kept) = two_bourbons().await?;
    let path = format!("/admin/catalog/{}/merge/{}", from.id, kept.id);
    let admin = admin().await?;
    let people = async |expected: u64| {
        app.get(&path)
            .acting_as(&admin)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("people", expected);
    };
    let person = create!(User::factory() { name: "Quill Harrow" }).await?;
    put_on_shelf(&person, &kept, Some(ShelfState::Owned)).await?;
    people(0).await;

    put_on_shelf(&person, &from, Some(ShelfState::Owned)).await?;
    put_on_shelf(&person, &from, Some(ShelfState::Owned)).await?;
    people(1).await;

    put_on_shelf(&User::factory().create().await?, &from, Some(ShelfState::Wishlist)).await?;
    people(2).await;
    app.get(&path).acting_as(&admin).await.assert_dont_see("Quill Harrow");
    Ok(())
}

#[laravel::test]
async fn story_7_13_merge_keeps_own_values_and_one_store_price(app: Application) -> laravel::Result<()> {
    let day = |month| date(2026, month, 1);
    for (on_from, on_kept, expected) in [
        (Some(("40", 5)), Some(("60", 6)), Some(("60", 6))),
        (Some(("40", 5)), None, Some(("40", 5))),
        (None, Some(("60", 6)), Some(("60", 6))),
        (None, None, None),
    ] {
        let (mut from, mut kept) = two_bourbons().await?;
        for (product, price) in [(&mut from, on_from), (&mut kept, on_kept)] {
            let Some((price, month)) = price else { continue };
            update!(product {
                store_price: price.parse::<Decimal>()?,
                store_price_on: day(month),
            })
            .await?;
        }
        let person = User::factory().create().await?;
        let mut bottle = add_bottles(&person, &from, &NewBottles::default()).await?.remove(0);
        update!(bottle {
            own_value: Decimal::from(150)
        })
        .await?;

        merge(&app, &from, &kept).await?;

        let now = stored(&kept).await?;
        let expected = expected.map(|(price, month)| Ok::<_, laravel::Error>((price.parse::<Decimal>()?, day(month))));
        assert_eq!(now.store_price.zip(now.store_price_on), expected.transpose()?);
        let bottle = Bottle::find_or_fail(bottle.id).await?;
        assert_eq!(
            (bottle.product_id, bottle.own_value),
            (kept.id, Some(Decimal::from(150)))
        );
    }
    Ok(())
}

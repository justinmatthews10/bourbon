//! The stash page asks the database the same number of questions however big the stash is.

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use app::models::{Product, StopperLetter, User};
use app::stash::NewBottles;
use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::prelude::*;

use common::add_bottles;

#[laravel::test]
async fn story_1_1_a_big_stash_takes_no_more_queries(app: Application) -> laravel::Result<()> {
    let queries = Arc::new(AtomicUsize::new(0));
    let counter = queries.clone();
    db::listen(move |_| {
        counter.fetch_add(1, Ordering::Relaxed);
    });

    let mut counts = Vec::new();
    for size in [2, 45] {
        let person = User::factory().create().await?;
        for number in 0..size {
            let name = format!("Zinc Heron {size} {number}");
            // Blanton's, so the stash works out the set of letters too.
            let product = create!(Product::factory().approved() { name: name, brand: "Blanton's" }).await?;
            let new = NewBottles {
                stopper_letter: Some(StopperLetter::B),
                ..NewBottles::default()
            };
            add_bottles(&person, &product, &new).await?;
        }
        for path in ["/shelf", "/shelf?q=zinc", "/shelf?status=sealed&rating=none"] {
            queries.store(0, Ordering::Relaxed);
            app.get(path)
                .acting_as(&person)
                .await
                .assert_inertia()
                .equals("bourbons.total", size);
            counts.push(queries.load(Ordering::Relaxed));
        }
    }
    println!("queries: {counts:?}");
    assert!(counts[0] > 0);
    assert_eq!(counts[..3], counts[3..]);
    Ok(())
}

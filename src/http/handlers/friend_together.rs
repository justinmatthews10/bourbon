use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use super::catalog::{self, ProductSummary};
use crate::friends::friend;
use crate::friends::profile::profile;
use crate::friends::together::{First, together};
use crate::http::Id;
use crate::models::{Product, User};

#[derive(Serialize)]
struct List<T> {
    whiskeys: Vec<Line<T>>,
    more: i64,
}

#[derive(Serialize)]
struct Line<T> {
    product: ProductSummary,
    #[serde(flatten)]
    facts: T,
}

/// The whiskeys in the lists, by id.
struct Catalog {
    products: HashMap<u64, Product>,
    photo_urls: HashMap<u64, String>,
}

pub async fn show(user: Authenticated<User>, Params(Id(id)): Params<Id>) -> laravel::Result<Page> {
    let friend = friend(&user, id).await?;
    let together = together(&user, &friend).await?;
    let catalog = Catalog::of(together.product_ids()).await?;
    Ok(inertia::render(
        "Friends/Together",
        props! {
            profile => profile(&user, &friend).await?,
            you_want => together.you_want.map(|list| catalog.describe(list)),
            they_want => together.they_want.map(|list| catalog.describe(list)),
            both_rated => together.both_rated.map(|list| catalog.describe(list)),
            favorites => together.favorites.map(|list| catalog.describe(list)),
        },
    ))
}

impl Catalog {
    async fn of(ids: Vec<u64>) -> laravel::Result<Self> {
        let products = Product::query()
            .filter(Product::id.is_in(ids))
            .with(Product::image)
            .get()
            .await?;
        Ok(Self {
            photo_urls: catalog::photo_urls(&products).await?,
            products: products.into_iter().map(|product| (product.id, product)).collect(),
        })
    }

    fn describe<T>(&self, list: First<T>) -> List<T> {
        let whiskeys = list.whiskeys.into_iter().filter_map(|whiskey| {
            let product = self.products.get(&whiskey.product_id)?;
            Some(Line {
                product: ProductSummary::new(product, self.photo_urls.get(&product.id).cloned()),
                facts: whiskey.facts,
            })
        });
        List {
            whiskeys: whiskeys.collect(),
            more: list.more,
        }
    }
}

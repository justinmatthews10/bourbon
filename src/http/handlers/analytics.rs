use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use super::catalog::{self, ProductSummary};
use crate::analytics::{
    best_styles, buy_again, distilleries, flavors, not_tried, price_and_rating, proof, rarities, store_prices, styles,
    summary,
};
use crate::models::{Product, User};
use crate::photos;

/// A whiskey in one of the lists.
#[derive(Serialize)]
struct Whiskey {
    #[serde(flatten)]
    product: ProductSummary,
    /// A link to their own photo of one of their bottles.
    my_photo_url: Option<String>,
}

/// "Your stats". It takes no parameters, so there's nothing to ask about anyone else.
pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    let buy_again = buy_again::of(&user).await?;
    let not_tried = not_tried::of(&user).await?;
    let ids: Vec<_> = buy_again
        .whiskeys
        .iter()
        .map(|whiskey| whiskey.id)
        .chain(not_tried.whiskeys.iter().map(|whiskey| whiskey.id))
        .collect();

    Ok(inertia::render(
        "Analytics/Index",
        props! {
            summary => summary::of(&user).await?,
            at_store_prices => store_prices::of(&user).await?,
            buy_again,
            not_tried,
            distilleries => distilleries::of(&user).await?,
            styles => styles::of(&user).await?,
            best_styles => best_styles::of(&user).await?,
            rarities => rarities::of(&user).await?,
            price_and_rating => price_and_rating::of(&user).await?,
            flavors => flavors::of(&user).await?,
            proof => proof::of(&user).await?,
            whiskeys => whiskeys(&user, &ids).await?,
        },
    ))
}

/// What the lists say about each whiskey, by its id.
async fn whiskeys(user: &User, ids: &[u64]) -> laravel::Result<HashMap<u64, Whiskey>> {
    let products = Product::query()
        .filter(Product::id.is_in(ids.iter().copied()))
        .with(Product::image)
        .get()
        .await?;
    let mut photo_urls = catalog::photo_urls(&products).await?;
    let mut my_photos = photos::of_bourbons(user, ids).await?;
    let whiskeys = products.iter().map(|product| {
        let whiskey = Whiskey {
            product: ProductSummary::new(product, photo_urls.remove(&product.id)),
            my_photo_url: my_photos.remove(&product.id),
        };
        (product.id, whiskey)
    });
    Ok(whiskeys.collect())
}

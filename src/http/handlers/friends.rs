use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use super::catalog::{self, ProductSummary};
use super::friend_settings;
use crate::friends::cards::{self, Hint};
use crate::friends::compare::Mark;
use crate::friends::{Friend, feed, friends, requests};
use crate::http::time_zone;
use crate::models::User;

/// A friend's whiskey, and what the person looking has of it.
#[derive(Serialize)]
struct Marked {
    product: ProductSummary,
    mark: Option<Mark>,
}

/// See `FriendCard` in resources/js/types/friends.ts.
#[derive(Serialize)]
struct Card {
    #[serde(flatten)]
    friend: Friend,
    owned: Option<i64>,
    wished: Option<i64>,
    bottles: Vec<Marked>,
    more: i64,
    hint: Option<Hint>,
}

pub async fn index(user: Authenticated<User>, request: Request) -> laravel::Result<Page> {
    // Before reading the news: anything that comes in between then still gets its dot.
    feed::seen(&user).await?;
    let friends = friends(&user).await?;

    Ok(inertia::render(
        "Friends/Index",
        props! {
            settings => friend_settings::of(&user),
            share_url => share_url(&user),
            requests => requests::waiting_for(&user).await?,
            latest => feed::latest(&user, &friends, &time_zone::of(&request)).await?,
            friends => cards(&user, friends).await?,
        },
    ))
}

async fn cards(user: &User, friends: Vec<Friend>) -> laravel::Result<Vec<Card>> {
    let cards::Cards { cards, products, marks } = cards::cards(user, friends).await?;
    let photo_urls = catalog::photo_urls(&products).await?;
    let products: HashMap<_, _> = products.iter().map(|product| (product.id, product)).collect();
    let marked = |id: u64| {
        let product = products.get(&id)?;
        Some(Marked {
            product: ProductSummary::new(product, photo_urls.get(&id).cloned()),
            mark: marks.get(&id).copied(),
        })
    };
    let cards = cards.into_iter().map(|card| Card {
        bottles: card.newest.into_iter().filter_map(marked).collect(),
        friend: card.friend,
        owned: card.owned,
        wished: card.wished,
        more: card.more,
        hint: card.hint,
    });
    Ok(cards.collect())
}

/// Opens the page to add this person. `None` without a username, which has no character that an address would change.
pub(super) fn share_url(user: &User) -> Option<String> {
    let username = user.username.as_ref()?;
    Some(format!(
        "{}/add/{username}",
        laravel::config().app.url.trim_end_matches('/')
    ))
}

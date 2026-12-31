//! The cards on the Friends page: what each friend has at a glance (story 8.7).

use std::collections::HashMap;

use laravel::db;
use serde::Serialize;

use super::Friend;
use super::compare::{self, Counts, Mark};
use crate::models::{Product, ShelfState, User};

const MOST_BOTTLES: i64 = 4;

/// What there is to find for the person looking.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", content = "count", rename_all = "snake_case")]
pub enum Hint {
    Want(i64),
    New(i64),
}

impl Hint {
    fn of(counts: &Counts) -> Option<Self> {
        match counts {
            Counts { want: 1.., .. } => Some(Self::Want(counts.want)),
            Counts { new: 1.., .. } => Some(Self::New(counts.new)),
            _ => None,
        }
    }
}

pub struct Card {
    pub friend: Friend,
    /// `None` when they keep the stash private.
    pub owned: Option<i64>,
    /// On their wishlist. `None` when they keep it private.
    pub wished: Option<i64>,
    /// By whiskey id, the newest first: what they own, or their wishlist if that's all they share.
    pub newest: Vec<u64>,
    /// How many more there are of those.
    pub more: i64,
    pub hint: Option<Hint>,
}

pub struct Cards {
    /// One for each friend, in the same order.
    pub cards: Vec<Card>,
    /// Everything that's on one of them, with its picture.
    pub products: Vec<Product>,
    /// What the person looking has of those.
    pub marks: HashMap<u64, Mark>,
}

/// The same number of queries for any number of friends.
pub async fn cards(viewer: &User, friends: Vec<Friend>) -> laravel::Result<Cards> {
    let counts = compare::counts(viewer, &friends).await?;
    let mut newest: HashMap<u64, Vec<Newest>> = HashMap::new();
    for one in newest_of(&friends).await? {
        newest.entry(one.user_id).or_default().push(one);
    }

    let mut cards = Vec::new();
    for friend in friends {
        let theirs = newest.remove(&friend.id()).unwrap_or_default();
        let (owned, wished): (Vec<_>, Vec<_>) = theirs.into_iter().partition(|one| one.state == ShelfState::Owned);
        let all = |listed: &[Newest]| listed.first().map_or(0, |one| one.of_all);
        let on_card = if friend.shares_stash() { &owned } else { &wished };
        let counts = counts.get(&friend.id());
        cards.push(Card {
            owned: counts.map(|counts| counts.owned),
            wished: friend.shares_wishlist().then(|| all(&wished)),
            newest: on_card.iter().map(|one| one.product_id).collect(),
            more: (all(on_card) - MOST_BOTTLES).max(0),
            hint: counts.and_then(Hint::of),
            friend,
        });
    }

    let ids: Vec<_> = cards.iter().flat_map(|card| card.newest.iter().copied()).collect();
    let products = Product::query()
        .filter(Product::id.is_in(&ids))
        .with(Product::image)
        .get()
        .await?;
    Ok(Cards {
        cards,
        products,
        marks: compare::marks(viewer, &ids).await?,
    })
}

#[derive(db::FromRow)]
struct Newest {
    user_id: u64,
    state: ShelfState,
    product_id: u64,
    /// How many whiskeys they have in this state.
    of_all: i64,
}

/// The first few of what each of them owns, and of their wishlist, as far as they share it. In the order of
/// `ShelfSort::RecentlyAdded` on their own page.
async fn newest_of(friends: &[Friend]) -> laravel::Result<Vec<Newest>> {
    let ids_of = |shares: fn(&Friend) -> bool| -> Vec<u64> {
        let sharing = friends.iter().filter(|friend| shares(friend)).map(Friend::id);
        // Nobody has id 0, and a list in a query can't be empty.
        sharing.chain([0]).collect()
    };
    let (stash, wishlist) = (ids_of(Friend::shares_stash), ids_of(Friend::shares_wishlist));
    db::query!(
        "with listed as (
            select entries.user_id, entries.state, entries.product_id,
                count(*) over (partition by entries.user_id, entries.state) as of_all,
                row_number() over (
                    partition by entries.user_id, entries.state
                    order by greatest(entries.created_at, bottles.newest) desc, products.name_key, products.id
                ) as place
            from shelf_entries as entries
            join products on products.id = entries.product_id and products.status = 'approved'
            left join lateral (
                select max(created_at) as newest from bottles
                where user_id = entries.user_id and product_id = entries.product_id and status <> 'finished'
            ) as bottles on true
            where (entries.state = 'owned' and entries.user_id in ({...stash}))
                or (entries.state = 'wishlist' and entries.user_id in ({...wishlist}))
        )
        select user_id, state, product_id, of_all from listed
        where place <= {MOST_BOTTLES}
        order by user_id, state, place"
    )
    .select_as::<Newest>()
    .await
}

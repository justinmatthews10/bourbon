//! A friend's stash, as far as they share it (stories 8.4 and 8.10).

use std::collections::HashMap;

use laravel::db::{self, Builder};
use serde::Serialize;

use super::Friend;
use super::compare::{Mark, Overlap};
use crate::models::{Product, ShelfState, User};
use crate::stash::listing::{self, Shelf};
use crate::stash::{shelf_lines, tastings};

/// What only a friend's stash can be asked, beside what one's own can.
#[laravel::query]
#[derive(Default)]
pub struct Comparing {
    compare: Option<Overlap>,
}

/// What the page's address asks for, as far as it applies and the friend shares it.
#[derive(Serialize)]
pub struct Asked {
    #[serde(flatten)]
    pub on_shelf: listing::Asked,
    compare: Option<Overlap>,
}

#[derive(Serialize)]
pub struct Filters {
    #[serde(flatten)]
    on_shelf: listing::Filters,
    compare: Option<Overlap>,
}

impl Asked {
    pub fn new(friend: &Friend, shelf: &Shelf, on_shelf: listing::Asked, Comparing { compare }: Comparing) -> Self {
        let on_shelf = shelf.allowed(on_shelf);
        let compare = compare.filter(|overlap| applies(*overlap, friend, &on_shelf));
        Self { on_shelf, compare }
    }

    pub fn filters(&self) -> Filters {
        Filters {
            on_shelf: self.on_shelf.filters(),
            compare: self.compare,
        }
    }
}

/// Whether it can leave anything of what's listed. All three are about whiskeys the friend owns, and `New` also about
/// those they tasted.
fn applies(overlap: Overlap, friend: &Friend, listed: &listing::Asked) -> bool {
    friend.shares_stash()
        && match listed.only_state() {
            Some(ShelfState::Owned) | None => true,
            Some(ShelfState::Tasted) => overlap == Overlap::New,
            Some(ShelfState::Wishlist) => false,
        }
}

pub fn bourbons(viewer: &User, friend: &Friend, shelf: &Shelf, asked: &Asked) -> Builder<Product> {
    shelf
        .bourbons(&asked.on_shelf)
        .when_some(asked.compare, |query, overlap| {
            query.filter(overlap.between(viewer, friend))
        })
}

/// How many whiskeys each leaves, together with everything else that's asked, if it were the one that's on. `None` for
/// one that doesn't apply.
#[derive(Serialize)]
pub struct Chips {
    want: Option<u64>,
    new: Option<u64>,
    both: Option<u64>,
}

pub async fn chips(viewer: &User, friend: &Friend, shelf: &Shelf, asked: &Asked) -> laravel::Result<Chips> {
    let count = async |overlap: Overlap| {
        if !applies(overlap, friend, &asked.on_shelf) {
            return Ok::<_, laravel::Error>(None);
        }
        let left = shelf.bourbons(&asked.on_shelf).filter(overlap.between(viewer, friend));
        left.count().await.map(Some)
    };
    Ok(Chips {
        want: count(Overlap::Want).await?,
        new: count(Overlap::New).await?,
        both: count(Overlap::Both).await?,
    })
}

/// What the person looking has of a whiskey themselves.
#[derive(Serialize)]
pub struct Mine {
    state: ShelfState,
    /// Their latest, "0.5" to "5".
    rating: Option<String>,
    mark: Option<Mark>,
}

/// By whiskey id, for those of `product_ids` that are on the viewer's own shelf.
pub async fn mine(viewer: &User, product_ids: &[u64]) -> laravel::Result<HashMap<u64, Mine>> {
    let ratings = tastings::ratings(viewer, product_ids).await?;
    let lines = shelf_lines(viewer, product_ids).await?;
    Ok(lines
        .into_values()
        .map(|line| {
            let rating = ratings.get(&line.product_id);
            let mine = Mine {
                state: line.state,
                rating: rating.map(|rating| rating.latest.normalized().to_string()),
                mark: Mark::of(line.state),
            };
            (line.product_id, mine)
        })
        .collect())
}

#[derive(Serialize)]
struct Note {
    nose: Option<String>,
    palate: Option<String>,
    finish: Option<String>,
}

/// What a friend said with their latest rating of a whiskey, beside the stars.
#[derive(Default, Serialize)]
pub struct Said {
    flavors: Vec<String>,
    /// `None` without one, or when they keep their notes private.
    note: Option<Note>,
}

/// With the note, before the friend's switch is followed.
#[derive(db::FromRow)]
struct Latest {
    product_id: u64,
    nose: Option<String>,
    palate: Option<String>,
    finish: Option<String>,
    #[db(json)]
    flavors: Vec<String>,
}

/// By whiskey id. It takes whiskeys that `bourbons` found.
pub async fn said(friend: &Friend, product_ids: &[u64]) -> laravel::Result<HashMap<u64, Said>> {
    if !friend.shares_stash() || product_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let friend_id = friend.id();
    let latest = db::query!(
        "select latest.product_id, latest.nose, latest.palate, latest.finish,
            to_json(array(
                select flavor_tags.name from tasting_flavor_tags used
                join flavor_tags on flavor_tags.id = used.flavor_tag_id
                where used.tasting_id = latest.id
                order by flavor_tags.id
            )) as flavors
        from (
            -- As in `stash::tastings::latest_first`.
            select distinct on (product_id) * from tastings
            where user_id = {friend_id} and product_id in ({...product_ids})
            order by product_id, tasted_on desc, id desc
        ) latest"
    )
    .select_as::<Latest>()
    .await?;
    Ok(latest
        .into_iter()
        .map(|latest| {
            let has_words = latest.nose.is_some() || latest.palate.is_some() || latest.finish.is_some();
            let said = Said {
                flavors: latest.flavors,
                note: (friend.shares_notes() && has_words).then_some(Note {
                    nose: latest.nose,
                    palate: latest.palate,
                    finish: latest.finish,
                }),
            };
            (latest.product_id, said)
        })
        .collect())
}

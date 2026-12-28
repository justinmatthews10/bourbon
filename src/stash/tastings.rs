//! Rating a bourbon, with or without notes, and changing or removing a rating later.
//!
//! A tasting's `updated_at` is its version: every change here sets it, also when only its flavors changed. A page sends
//! back the one it showed, so a form left open in another tab can't undo newer work.

use std::collections::HashMap;

use laravel::db::{self, Builder};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use laravel::validation::InvalidInput;

use crate::models::{FlavorTag, Product, Tasting, User};
use crate::rules::Paragraphs;
use crate::stash::{dates, lock, releases, shelf};

/// The rating form. Everything but the stars and the date is optional.
#[laravel::input]
#[validate(authenticated)]
#[derive(Clone, Debug)]
pub struct TastingForm {
    #[validate(bail, required.message("Choose from half a star to 5 stars."), between(0.5, 5).message("Choose from half a star to 5 stars."), multiple_of(0.5).message("Choose whole or half stars."), invalid = "Choose from half a star to 5 stars.")]
    pub stars: Decimal,
    #[validate(required.message("Enter the date you tasted it."), invalid = "Enter the date you tasted it.")]
    pub tasted_on: Date,
    #[validate(invalid = "Choose a release from the list, or none.")]
    pub release_id: Option<u64>,
    #[validate(max_length(1000).message("Use :max characters or fewer."), Paragraphs)]
    pub nose: Option<String>,
    #[validate(max_length(1000).message("Use :max characters or fewer."), Paragraphs)]
    pub palate: Option<String>,
    #[validate(max_length(1000).message("Use :max characters or fewer."), Paragraphs)]
    pub finish: Option<String>,
    #[serde(default)]
    #[validate(invalid = "Choose flavors from the list.")]
    pub flavor_tags: Vec<u64>,
}

pub enum Rated {
    /// `put_on_shelf` is true if the bourbon wasn't on the shelf before.
    Saved { put_on_shelf: bool },
    /// The page sent the same form twice.
    AlreadySaved,
    /// The bourbon was merged into another one.
    Merged,
}

/// What someone's own ratings of one bourbon add up to.
#[derive(Clone, Debug, PartialEq, Eq, db::FromRow)]
pub struct Rating {
    pub product_id: u64,
    pub latest: Decimal,
    /// To one decimal.
    pub average: Decimal,
    pub tastings: i64,
}

/// Saves a rating. A bourbon that wasn't on the shelf is Tasted now. `shown_newest` is the highest id among the
/// person's tastings of it when the page was made, 0 without any: an equal one saved since is this form sent twice.
pub async fn rate(user: &User, product_id: u64, form: &TastingForm, shown_newest: u64) -> laravel::Result<Rated> {
    check_date(form)?;
    check_flavors(form).await?;

    db::transaction(async |_| {
        if lock::bourbon(user, product_id).await?.is_none() {
            return Ok(Rated::Merged);
        }
        releases::check(product_id, form.release_id).await?;

        // No id is higher than this, and the database can't compare with one that is.
        let shown_newest = shown_newest.min(i64::MAX.unsigned_abs());
        let since = of_bourbon(user, product_id).filter(Tasting::id.gt(shown_newest));
        for saved in since.with(Tasting::flavor_tags).get().await? {
            if says_the_same(&saved, form) {
                return Ok(Rated::AlreadySaved);
            }
        }

        let put_on_shelf = shelf::entry(user, product_id).await?.is_none();
        let tasting = create!(Tasting {
            user: user,
            product_id: product_id,
            release_id: form.release_id,
            tasted_on: form.tasted_on,
            stars: &form.stars,
            nose: form.nose.as_deref(),
            palate: form.palate.as_deref(),
            finish: form.finish.as_deref(),
        })
        .await?;
        tasting.flavor_tags().sync(&tag_ids(form)).await?;
        shelf::settle(user, product_id).await?;
        Ok(Rated::Saved { put_on_shelf })
    })
    .await
}

/// Replaces everything on a tasting with what's on the form. `None` if the tasting isn't how the page showed it any
/// more: `shown_version` is the `updated_at` it had.
pub async fn change(
    user: &User,
    tasting_id: u64,
    shown_version: Option<Timestamp>,
    form: &TastingForm,
) -> laravel::Result<Option<Tasting>> {
    check_date(form)?;
    check_flavors(form).await?;

    db::transaction(async |_| {
        let mut tasting = lock::tasting(user, tasting_id).await?;
        // Also for a second tap, whose page still shows how it was before the first.
        if says_the_same(&tasting, form) {
            return Ok(Some(tasting));
        }
        if shown_version != Some(tasting.updated_at) {
            return Ok(None);
        }

        releases::check(tasting.product_id, form.release_id).await?;
        update!(tasting {
            release_id: form.release_id,
            tasted_on: form.tasted_on,
            stars: &form.stars,
            nose: form.nose.as_deref(),
            palate: form.palate.as_deref(),
            finish: form.finish.as_deref(),
            updated_at: laravel::now(),
        })
        .await?;
        tasting.flavor_tags().sync(&tag_ids(form)).await?;
        shelf::settle(user, tasting.product_id).await?;
        Ok(Some(tasting))
    })
    .await
}

/// Deletes a tasting for good. `None` if it isn't how the page showed it any more, as for `change`.
pub async fn remove(
    user: &User,
    tasting_id: u64,
    shown_version: Option<Timestamp>,
) -> laravel::Result<Option<Tasting>> {
    db::transaction(async |_| {
        let tasting = lock::tasting(user, tasting_id).await?;
        if shown_version != Some(tasting.updated_at) {
            return Ok(None);
        }

        let gone = tasting.clone();
        tasting.delete().await?;
        shelf::settle(user, gone.product_id).await?;
        Ok(Some(gone))
    })
    .await
}

/// The person's latest rating and average for each of these bourbons, by bourbon id. Those they never rated are left
/// out.
pub async fn ratings(user: &User, product_ids: &[u64]) -> laravel::Result<HashMap<u64, Rating>> {
    if product_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let user_id = user.id;
    let ratings = db::query!(
        "select product_id,
            -- As in `latest_first`.
            (array_agg(stars order by tasted_on desc, id desc))[1] as latest,
            round(avg(stars), 1) as average,
            count(*) as tastings
        from tastings where user_id = {user_id} and product_id in ({...product_ids})
        group by product_id"
    )
    .select_as::<Rating>()
    .await?;
    Ok(ratings.into_iter().map(|rating| (rating.product_id, rating)).collect())
}

/// The id of someone's newest tasting of a bourbon, 0 for none.
pub async fn newest(user: &User, product_id: u64) -> laravel::Result<u64> {
    Ok(of_bourbon(user, product_id).max(Tasting::id).await?.unwrap_or(0))
}

/// What "latest" and "newest first" mean everywhere: by the date tasted, then by when it was added.
pub fn latest_first(tastings: Builder<Tasting>) -> Builder<Tasting> {
    tastings
        .order_by(Tasting::tasted_on.desc())
        .order_by(Tasting::id.desc())
}

/// Inside a query about bourbons: the person's latest rating of each, null without one.
pub(super) fn latest_stars(user_id: u64) -> Builder {
    Tasting::query()
        .filter(Tasting::user_id.eq(user_id) & Tasting::product_id.eq(Product::id))
        .scope(latest_first)
        .limit(1)
        .select_column(Tasting::stars)
}

pub fn of_bourbon(user: &User, product_id: u64) -> Builder<Tasting> {
    user.tastings().filter(Tasting::product_id.eq(product_id))
}

fn check_date(form: &TastingForm) -> laravel::Result<()> {
    match dates::problem(form.tasted_on) {
        Some(problem) => Err(InvalidInput::new().with("tasted_on", problem).into()),
        None => Ok(()),
    }
}

/// Fails unless every flavor on the form is on the list the page offers. Compared here, not in a query: a form can hold
/// any number of them, and ids the database can't even hold.
async fn check_flavors(form: &TastingForm) -> laravel::Result<()> {
    let known = FlavorTag::query().pluck(FlavorTag::id).await?;
    if form.flavor_tags.len() <= known.len() && form.flavor_tags.iter().all(|id| known.contains(id)) {
        return Ok(());
    }
    let problem = "Choose flavors from the list.";
    Err(InvalidInput::new().with("flavor_tags", problem).into())
}

/// In order, each once.
fn tag_ids(form: &TastingForm) -> Vec<u64> {
    let mut ids = form.flavor_tags.clone();
    ids.sort_unstable();
    ids.dedup();
    ids
}

fn says_the_same(tasting: &Tasting, form: &TastingForm) -> bool {
    let mut tags: Vec<_> = tasting.flavor_tags.iter().map(|tag| tag.id).collect();
    tags.sort_unstable();

    tasting.stars == form.stars
        && tasting.tasted_on == form.tasted_on
        && tasting.release_id == form.release_id
        && tasting.nose == form.nose
        && tasting.palate == form.palate
        && tasting.finish == form.finish
        && tags == tag_ids(form)
}

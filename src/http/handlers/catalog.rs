use std::collections::HashMap;

use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::storage;
use serde::Serialize;

use super::{bottles, tastings};
use crate::catalog::photo_license::license_url;
use crate::catalog::{kept_product, search_text};
use crate::friends::on_bourbon;
use crate::models::{
    Availability, Image, ImageKind, PriceRange, Product, ProductAlias, ProductStatus, ReleaseKind, ShelfState, Style,
    User,
};
use crate::stash::shelf_lines;

const PER_PAGE: u64 = 20;

#[laravel::query]
pub struct Search {
    #[default]
    q: String,
    /// To rate one instead of adding one.
    #[default]
    rate: bool,
    /// To add one as this, from the stash.
    add: Option<ShelfState>,
}

/// Where a suggestion stands. Only the person who sent it ever sees one that isn't approved.
#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum Review {
    Pending,
    Rejected,
}

impl Review {
    fn of(product: &Product) -> Option<Self> {
        match product.status {
            ProductStatus::Draft => Some(Self::Pending),
            ProductStatus::Rejected => Some(Self::Rejected),
            ProductStatus::Approved | ProductStatus::Merged => None,
        }
    }
}

#[derive(Serialize)]
pub struct ProductSummary {
    id: u64,
    name: String,
    brand: String,
    styles: Vec<Style>,
    proof: String,
    age_years: Option<i16>,
    availability: Option<Availability>,
    review: Option<Review>,
    /// `None` means the app draws the bottle.
    photo_url: Option<String>,
}

impl ProductSummary {
    pub fn new(product: &Product, photo_url: Option<String>) -> Self {
        Self {
            id: product.id,
            name: product.name.clone(),
            brand: product.brand.clone(),
            styles: product.styles.to_vec(),
            proof: product.proof.normalized().to_string(),
            age_years: product.age_years,
            availability: product.availability,
            review: Review::of(product),
            photo_url,
        }
    }
}

#[derive(Serialize)]
pub struct Mashbill {
    corn: i16,
    rye: i16,
    wheat: i16,
    barley: i16,
}

impl Mashbill {
    /// `None` means undisclosed.
    pub fn of(product: &Product) -> Option<Self> {
        Some(Self {
            corn: product.corn_percent?,
            rye: product.rye_percent?,
            wheat: product.wheat_percent?,
            barley: product.barley_percent?,
        })
    }
}

#[derive(Serialize)]
struct PhotoCredit {
    credit: String,
    source_url: Option<String>,
    license: String,
    license_url: Option<String>,
}

#[derive(Serialize)]
pub struct ReleaseLine {
    id: u64,
    kind: ReleaseKind,
    label: String,
    /// `None` means the same as the bourbon itself, and so for `availability`.
    proof: Option<String>,
    availability: Option<Availability>,
}

#[derive(Serialize)]
struct ProductDetails {
    #[serde(flatten)]
    summary: ProductSummary,
    distillery: String,
    /// `None` means undisclosed.
    mashbill: Option<Mashbill>,
    price_range: Option<PriceRange>,
    description: Option<String>,
    aliases: Vec<String>,
    releases: Vec<ReleaseLine>,
    photo_credit: Option<PhotoCredit>,
    rejection_reason: Option<String>,
}

fn photo(product: &Product) -> Option<&Image> {
    product
        .image
        .as_ref()
        .filter(|image| image.kind == ImageKind::LicensedPhoto)
}

async fn photo_url(product: &Product) -> laravel::Result<Option<String>> {
    match photo(product) {
        Some(photo) => Ok(Some(storage::disk("public")?.url(&photo.path).await?)),
        None => Ok(None),
    }
}

/// The licensed photos, by bourbon id. The bourbons' images have to be loaded.
pub async fn photo_urls(products: &[Product]) -> laravel::Result<HashMap<u64, String>> {
    let mut urls = HashMap::new();
    for product in products {
        if let Some(url) = photo_url(product).await? {
            urls.insert(product.id, url);
        }
    }
    Ok(urls)
}

pub async fn index(user: Authenticated<User>, Query(search): Query<Search>) -> laravel::Result<Response> {
    let q = search_text::clean(&search.q);
    let products = Product::query()
        .filter(Product::visible_to(&user))
        .scope(|query| Product::matching(query, &q))
        .with(Product::image)
        .paginate(PER_PAGE)
        .await?
        .appends([("q", &q)]);
    let Search { rate, add, .. } = search;

    // The list can shrink after a page was bookmarked or left open.
    if products.current_page() > products.last_page() {
        return Ok(Redirect::to(products.url(products.last_page())).into_response());
    }

    let ids: Vec<_> = products.items().iter().map(|product| product.id).collect();
    let mine = shelf_lines(&user, &ids).await?;
    let my_ratings = tastings::latest(&user, &ids).await?;
    let mut photo_urls = photo_urls(products.items()).await?;
    let products = products.map(|product| {
        let photo_url = photo_urls.remove(&product.id);
        ProductSummary::new(&product, photo_url)
    });

    Ok(inertia::render("Catalog/Index", props! { q, rate, add, products, mine, my_ratings }).into_response())
}

pub async fn show(user: Authenticated<User>, Params(id): Params<i64>, session: Session) -> laravel::Result<Response> {
    let visible = Product::query().filter(Product::visible_to(&user));

    if let Some(kept_id) = kept_product::kept_id(id).await? {
        let kept = visible.find_or_fail(kept_id).await?;
        let duplicate = "That one was a duplicate. This is the one we kept.";
        // After a change on the old page, it says first what came of that.
        let status = match session.get::<String>("status") {
            Some(outcome) => format!("{outcome} {duplicate}"),
            None => duplicate.to_owned(),
        };
        return Ok(redirect!(show, kept.id).with("status", status).into_response());
    }

    let mut product = visible
        .with((
            Product::image,
            Product::submission,
            Product::aliases.query(|aliases| aliases.order_by(ProductAlias::name)),
        ))
        .find_or_fail(id)
        .await?;
    product.load_releases().await?;
    let photo_url = photo_url(&product).await?;

    Ok(inertia::render(
        "Catalog/Show",
        props! {
            product => details(&product, photo_url),
            mine => bottles::on_shelf(&user, &product).await?,
            tastings => tastings::history(&user, product.id).await?,
            friends => on_bourbon::friends_on(&user, product.id).await?,
        },
    )
    .into_response())
}

fn details(product: &Product, photo_url: Option<String>) -> ProductDetails {
    let rejection_reason = match (product.status, product.submission.as_ref()) {
        (ProductStatus::Rejected, Some(submission)) => submission.rejection_reason.clone(),
        _ => None,
    };

    ProductDetails {
        summary: ProductSummary::new(product, photo_url),
        distillery: product.distillery_name.clone(),
        mashbill: Mashbill::of(product),
        price_range: product.price_range,
        description: product.description.clone(),
        aliases: product.aliases.iter().map(|alias| alias.name.clone()).collect(),
        releases: release_lines(product),
        photo_credit: photo(product).map(|photo| PhotoCredit {
            credit: photo.credit.clone(),
            source_url: photo.source_url.clone(),
            license: photo.license.clone(),
            license_url: license_url(&photo.license),
        }),
        rejection_reason,
    }
}

/// The product's releases have to be loaded.
pub fn release_lines(product: &Product) -> Vec<ReleaseLine> {
    product
        .releases
        .iter()
        .map(|release| ReleaseLine {
            id: release.id,
            kind: release.kind,
            label: release.label.clone(),
            proof: release.proof.as_ref().map(|proof| proof.normalized().to_string()),
            availability: release.availability,
        })
        .collect()
}

//! What someone's own bottles and ratings say about their collection (Job 7), one file for each part of the page.
//!
//! Every function here takes only the person it's about, and every query is limited to that person's rows. Figures are
//! compared before they're rounded. `chart: None` means there's too little to draw yet.

pub mod best_styles;
pub mod buy_again;
pub mod distilleries;
pub mod flavors;
pub mod not_tried;
pub mod price_and_rating;
pub mod proof;
pub mod rarities;
pub mod store_prices;
pub mod styles;
pub mod summary;

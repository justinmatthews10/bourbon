//! What someone's own bottles and ratings say about their collection (Job 7), one file for each part of the page.
//!
//! Every function here takes only the person it's about, and every query is limited to that person's rows. Figures are
//! compared before they're rounded. `chart: None` means there's too little to draw yet.
//!
//! "Today" is always `laravel::time::today()`, never the database's own clock, so that tests can set it.

pub mod bottle_life;
pub mod flavors;
pub mod price_and_rating;
pub mod proof;
pub mod spending;
pub mod styles;
pub mod summary;

//! What people do with the bourbons on their own shelf: bottles (`bottles`), and the state of a shelf entry (`shelf`).
//!
//! Every function here is safe to call with ids from a page: someone else's bottle, or a bourbon the person can't see,
//! is a 404. `None` or `Changed` means the page was out of date, so nothing was changed, and the page has to say so.

pub mod bottles;
pub mod dates;
mod lines;
pub mod listing;
pub mod lock;
pub mod merge;
mod new_bottles;
mod releases;
pub mod shelf;
pub mod stoppers;
pub mod tastings;

pub use lines::{ShelfLine, shelf_lines};
pub use new_bottles::{NewBottles, amount_as_typed, as_typed};

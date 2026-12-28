//! What kinds of whiskey fill the shelf (story 7.7).

use serde::Serialize;

use crate::models::{Style, User};

#[derive(Debug, Serialize)]
pub struct Styles {
    /// The most bottles first. The page puts equal ones in order, because it knows the names people see.
    pub chart: Option<Vec<StyleCount>>,
    /// Sealed or open bottles of a whiskey without a style.
    pub not_counted: i64,
}

#[derive(Debug, Serialize)]
pub struct StyleCount {
    pub style: Style,
    /// One with several styles counts once in each.
    pub bottles: i64,
}

pub async fn of(_user: &User) -> laravel::Result<Styles> {
    Ok(Styles {
        chart: None,
        not_counted: 0,
    })
}

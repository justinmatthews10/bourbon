//! The same data as tables for a spreadsheet, one row per bourbon, bottle or rating.

use serde::Serialize;

use super::{Bourbon, Export, ExportedBottle, ExportedRelease};
use crate::models::BottleStatus;

pub fn stash(export: &Export) -> String {
    let header = [
        "Bourbon",
        "Brand",
        "Distillery",
        "Proof",
        "Age (years)",
        "Rarity",
        "On your shelf",
        "Added on (UTC)",
        "Bottles left",
        "Latest rating",
    ];
    let on_shelf = export.bourbons.iter().filter(|bourbon| bourbon.shelf.is_some());
    table(
        &header,
        on_shelf.map(|bourbon| {
            vec![
                bourbon.name.clone(),
                bourbon.brand.clone(),
                bourbon.distillery.clone(),
                text(bourbon.proof),
                text(bourbon.age_years),
                text(bourbon.rarity),
                word(bourbon.shelf),
                text(bourbon.on_shelf_since).chars().take("2026-01-31".len()).collect(),
                bottles_left(bourbon).to_string(),
                text(bourbon.ratings.last().and_then(|rating| rating.stars)),
            ]
        }),
    )
}

pub fn bottles(export: &Export) -> String {
    let header = [
        "Bourbon",
        "Brand",
        "Release",
        "Status",
        "Price",
        "Store",
        "Bought on",
        "Size (ml)",
        "Opened on",
        "Finished on",
        "Stopper letter",
        "Your own value",
    ];
    let rows = export.bourbons.iter().flat_map(|bourbon| {
        bourbon.bottles.iter().map(|bottle| {
            let mut row = named(bourbon, bottle.release.as_ref());
            row.extend([
                word(Some(bottle.status)),
                text(bottle.price),
                text(bottle.store.as_ref()),
                text(bottle.purchased_on),
                bottle.size_ml.to_string(),
                text(bottle.opened_on),
                text(bottle.finished_on),
                word(bottle.stopper_letter),
                text(bottle.own_value),
            ]);
            row
        })
    });
    table(&header, rows)
}

pub fn ratings(export: &Export) -> String {
    let header = [
        "Bourbon",
        "Brand",
        "Release",
        "Tasted on",
        "Stars",
        "Nose",
        "Palate",
        "Finish",
        "Flavors",
    ];
    let rows = export.bourbons.iter().flat_map(|bourbon| {
        bourbon.ratings.iter().map(|rating| {
            let mut row = named(bourbon, rating.release.as_ref());
            row.extend([
                rating.tasted_on.to_string(),
                text(rating.stars),
                text(rating.nose.as_ref()),
                text(rating.palate.as_ref()),
                text(rating.finish.as_ref()),
                rating.flavors.join(", "),
            ]);
            row
        })
    });
    table(&header, rows)
}

/// Sealed and open ones, as the app counts them.
fn bottles_left(bourbon: &Bourbon) -> usize {
    let left = |bottle: &&ExportedBottle| bottle.status != BottleStatus::Finished;
    bourbon.bottles.iter().filter(left).count()
}

fn named(bourbon: &Bourbon, release: Option<&ExportedRelease>) -> Vec<String> {
    vec![
        bourbon.name.clone(),
        bourbon.brand.clone(),
        text(release.map(|release| &release.label)),
    ]
}

fn text(value: Option<impl ToString>) -> String {
    value.map(|value| value.to_string()).unwrap_or_default()
}

/// The word the JSON uses, such as `sealed`.
fn word(value: Option<impl Serialize>) -> String {
    let json = value.and_then(|value| serde_json::to_value(value).ok());
    json.and_then(|json| json.as_str().map(str::to_owned))
        .unwrap_or_default()
}

fn table(header: &[&str], rows: impl Iterator<Item = Vec<String>>) -> String {
    // Without this mark, Excel garbles letters like é.
    let mut csv = String::from("\u{feff}");
    let header = header.iter().map(|name| (*name).to_owned()).collect();
    for row in std::iter::once(header).chain(rows) {
        let cells: Vec<_> = row.iter().map(|value| cell(value)).collect();
        csv.push_str(&cells.join(","));
        csv.push_str("\r\n");
    }
    csv
}

/// A spreadsheet runs a cell that starts with one of these as a formula, and other people suggest bourbon names. A quote
/// in front makes it plain text. Some spreadsheets also start a new cell at a semicolon or a tab.
fn cell(value: &str) -> String {
    let mut safe = String::with_capacity(value.len());
    let mut starts = true;
    for (position, letter) in value.char_indices() {
        if starts && value[position..].trim_start_matches(skipped).starts_with(FORMULA_SIGNS) {
            safe.push('\'');
        }
        safe.push(letter);
        starts = matches!(letter, ';' | '\t');
    }
    if safe.contains([',', '"', ';', '\t', '\n', '\r']) {
        return format!("\"{}\"", safe.replace('"', "\"\""));
    }
    safe
}

/// The second four are the wide ones of East Asian keyboards.
const FORMULA_SIGNS: [char; 8] = ['=', '+', '-', '@', '＝', '＋', '－', '＠'];

fn skipped(letter: char) -> bool {
    letter.is_whitespace() || letter == '\u{feff}'
}

#[cfg(test)]
mod tests {
    use super::cell;

    #[test]
    fn sec_6_1_no_cell_runs_as_a_formula() {
        for value in ["=1+1", "+1", "-1", "@A1", " =1", "\t=1", "\r=1", "＝1", "\u{feff}=1"] {
            let written = cell(value);
            let start = written.trim_start_matches('"');
            assert!(start.starts_with('\''), "{value:?} became {written:?}");
        }
    }

    #[test]
    fn sec_6_1_no_formula_after_a_semicolon_or_tab() {
        assert_eq!(cell("a;=1"), "\"a;'=1\"");
        assert_eq!(cell("a; \t+1"), "\"a;' \t'+1\"");
        assert_eq!(cell("oak; sweet"), "\"oak; sweet\"");
    }

    #[test]
    fn story_6_1_cells_keep_commas_quotes_and_lines() {
        assert_eq!(cell("plain"), "plain");
        assert_eq!(cell("oak, \"sweet\"\nlong"), "\"oak, \"\"sweet\"\"\nlong\"");
        assert_eq!(cell("4-year"), "4-year");
    }
}

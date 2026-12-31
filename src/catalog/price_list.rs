//! The list of store prices that `catalog:prices` loads: `data/seed/store-prices.csv`.

use std::collections::BTreeMap;

use laravel::numeric::Decimal;

const HEAD: &str = "draft,approx_store_price,size_ml";
const HIGHEST: i64 = 1_000_000;

/// The price of a 750 ml bottle, by the name of the draft file without `.json`.
pub type Prices = BTreeMap<String, Decimal>;

/// Fails at the first line that isn't right, so a list with a mistake changes nothing.
pub fn parse(list: &str) -> Result<Prices, String> {
    let mut lines = list.lines();
    if lines.next() != Some(HEAD) {
        return Err(format!("The first line has to be {HEAD}."));
    }

    let mut prices = Prices::new();
    for (index, line) in lines.enumerate() {
        let problem = |problem: &str| format!("Line {}: {problem}", index + 2);
        let cells: Vec<_> = line.split(',').collect();
        let [draft, price, size_ml] = cells[..] else {
            return Err(problem("It needs a draft, a price and a size."));
        };
        let price = for_750_ml(price, size_ml).ok_or_else(|| {
            problem("The price has to be above 0 and under 1,000,000, and the size a whole number of ml above 0.")
        })?;
        if prices.insert(draft.to_owned(), price).is_some() {
            return Err(problem("This draft is on the list twice."));
        }
    }
    Ok(prices)
}

fn for_750_ml(price: &str, size_ml: &str) -> Option<Decimal> {
    let price: Decimal = price.parse().ok()?;
    let size_ml: u16 = size_ml.parse().ok().filter(|size| *size > 0)?;
    let scaled = (price * Decimal::from(750) / Decimal::from(size_ml)).round(2);
    (scaled > Decimal::from(0) && scaled < Decimal::from(HIGHEST)).then_some(scaled)
}

#[cfg(test)]
mod tests {
    use super::for_750_ml;

    #[test]
    fn story_7_13_list_prices_become_those_of_750_ml() {
        for (price, size_ml, expected) in [
            ("45", "750", "45"),
            ("80", "700", "85.71"),
            ("70", "700", "75"),
            ("44", "700", "47.14"),
        ] {
            assert_eq!(
                for_750_ml(price, size_ml),
                expected.parse().ok(),
                "{price} for {size_ml} ml"
            );
        }
    }
}

//! What a whiskey label may claim (27 CFR Part 5, summarized in `docs/product/catalog.md`). An entry that breaks a
//! rule can't be approved.

use std::fmt;

use laravel::numeric::Decimal;

use crate::models::Style;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrokenRule {
    BourbonUnder80Proof,
    WhiskeyUnder80Proof,
    StraightUnder2Years,
    StraightRyeUnder2Years,
    BondedNot100Proof,
    BondedUnder4Years,
    BourbonUnder51PercentCorn,
    TennesseeUnder51PercentCorn,
    BothBourbonAndOther,
}

impl BrokenRule {
    /// The field to show the message on.
    pub fn field(self) -> &'static str {
        match self {
            Self::BourbonUnder80Proof | Self::WhiskeyUnder80Proof | Self::BondedNot100Proof => "proof",
            Self::StraightUnder2Years | Self::StraightRyeUnder2Years | Self::BondedUnder4Years => "age_years",
            Self::BourbonUnder51PercentCorn | Self::TennesseeUnder51PercentCorn => "corn_percent",
            Self::BothBourbonAndOther => "styles",
        }
    }
}

impl fmt::Display for BrokenRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::BourbonUnder80Proof => "Bourbon is bottled at 80 proof or higher.",
            Self::StraightUnder2Years => "Straight bourbon is at least 2 years old.",
            Self::WhiskeyUnder80Proof => "Whiskey is bottled at 80 proof or higher.",
            Self::StraightRyeUnder2Years => "Straight rye is at least 2 years old.",
            Self::BondedNot100Proof => "Bottled-in-bond is exactly 100 proof.",
            Self::BondedUnder4Years => "Bottled-in-bond is at least 4 years old.",
            Self::BourbonUnder51PercentCorn => "Bourbon is made from at least 51% corn.",
            Self::TennesseeUnder51PercentCorn => "Tennessee whiskey is made from at least 51% corn.",
            Self::BothBourbonAndOther => "Choose bourbon or another kind of whiskey, not both.",
        })
    }
}

/// An entry is a bourbon unless one of its styles says it's another whiskey, so "wheated" alone still means a bourbon.
/// The 80 proof minimum is the same for all of them.
///
/// `age_years` is `None` for no age statement. That passes: an unstated age is unknown, not too young. The same goes for
/// `corn_percent` when the mashbill is undisclosed.
///
/// A release can have its own proof, so check each one that does with the product's styles and age.
pub fn broken_rules(
    styles: &[Style],
    proof: &Decimal,
    age_years: Option<i16>,
    corn_percent: Option<i16>,
) -> Vec<BrokenRule> {
    let other = styles.iter().any(|style| style.is_other_whiskey());
    let tennessee = styles.contains(&Style::Tennessee);
    let straight_rye = styles.contains(&Style::StraightRye);
    let straight = styles.contains(&Style::StraightBourbon);
    let bonded = styles.contains(&Style::BottledInBond);
    let called_bourbon = straight || styles.contains(&Style::Bourbon);
    let under_80 = *proof < Decimal::from(80);
    let little_corn = corn_percent.is_some_and(|corn| corn < 51);
    let younger_than = |years| age_years.is_some_and(|age| age < years);

    [
        (other && called_bourbon, BrokenRule::BothBourbonAndOther),
        (under_80 && !other, BrokenRule::BourbonUnder80Proof),
        (under_80 && other, BrokenRule::WhiskeyUnder80Proof),
        (straight && younger_than(2), BrokenRule::StraightUnder2Years),
        (straight_rye && younger_than(2), BrokenRule::StraightRyeUnder2Years),
        (bonded && *proof != Decimal::from(100), BrokenRule::BondedNot100Proof),
        (bonded && younger_than(4), BrokenRule::BondedUnder4Years),
        (little_corn && !other, BrokenRule::BourbonUnder51PercentCorn),
        (little_corn && tennessee, BrokenRule::TennesseeUnder51PercentCorn),
    ]
    .into_iter()
    .filter_map(|(broken, rule)| broken.then_some(rule))
    .collect()
}

#[cfg(test)]
mod tests {
    use super::BrokenRule::*;
    use super::*;

    fn check(styles: &[Style], proof: &str, age_years: Option<i16>) -> Vec<BrokenRule> {
        broken_rules(styles, &proof.parse().unwrap(), age_years, None)
    }

    #[test]
    fn story_a_1_every_bourbon_is_80_proof_or_higher() {
        for styles in [&[Style::Bourbon][..], &[Style::Wheated], &[]] {
            assert_eq!(check(styles, "79.9", None), [BourbonUnder80Proof]);
            assert_eq!(check(styles, "79.99", None), [BourbonUnder80Proof]);
            assert_eq!(check(styles, "80", None), []);
            assert_eq!(check(styles, "80.1", None), []);
        }
    }

    #[test]
    fn story_a_1_every_bourbon_is_51_percent_corn_or_more() {
        let check = |corn| broken_rules(&[Style::Wheated], &Decimal::from(90), None, corn);
        assert_eq!(check(Some(50)), [BourbonUnder51PercentCorn]);
        assert_eq!(check(Some(51)), []);
        assert_eq!(check(None), []);
        assert_eq!(BourbonUnder51PercentCorn.field(), "corn_percent");
    }

    #[test]
    fn story_a_1_straight_is_2_years_or_older() {
        let straight = [Style::StraightBourbon];
        assert_eq!(check(&straight, "90", Some(1)), [StraightUnder2Years]);
        assert_eq!(check(&straight, "90", Some(2)), []);
        assert_eq!(check(&straight, "90", Some(3)), []);
    }

    #[test]
    fn story_a_1_bonded_is_exactly_100_proof() {
        let bonded = [Style::BottledInBond];
        assert_eq!(check(&bonded, "99.9", Some(4)), [BondedNot100Proof]);
        assert_eq!(check(&bonded, "100", Some(4)), []);
        assert_eq!(check(&bonded, "100.00", Some(4)), []);
        assert_eq!(check(&bonded, "100.1", Some(4)), [BondedNot100Proof]);
    }

    #[test]
    fn story_a_1_bonded_is_4_years_or_older() {
        let bonded = [Style::BottledInBond];
        for too_young in [1, 2, 3] {
            assert_eq!(check(&bonded, "100", Some(too_young)), [BondedUnder4Years]);
        }
        assert_eq!(check(&bonded, "100", Some(4)), []);
        assert_eq!(check(&bonded, "100", Some(5)), []);
    }

    #[test]
    fn other_whiskeys_have_their_own_rules() {
        let check = |styles: &[Style], proof: &str, age, corn| broken_rules(styles, &proof.parse().unwrap(), age, corn);
        assert_eq!(
            check(&[Style::StraightRye, Style::BottledInBond], "100", Some(4), Some(37)),
            []
        );
        assert_eq!(check(&[Style::ScotchSingleMalt], "86", Some(12), Some(0)), []);
        assert_eq!(
            check(&[Style::ScotchSingleMalt], "79.9", None, None),
            [WhiskeyUnder80Proof]
        );
        assert_eq!(
            check(&[Style::StraightRye], "90", Some(1), None),
            [StraightRyeUnder2Years]
        );
        assert_eq!(
            check(&[Style::Tennessee], "80", None, Some(50)),
            [TennesseeUnder51PercentCorn]
        );
        assert_eq!(check(&[Style::Tennessee], "80", None, Some(80)), []);
        for bourbon in [Style::Bourbon, Style::StraightBourbon] {
            assert_eq!(check(&[bourbon, Style::Irish], "80", None, None), [BothBourbonAndOther]);
        }
        assert_eq!(BothBourbonAndOther.field(), "styles");
    }

    #[test]
    fn story_a_1_no_age_statement_passes() {
        assert_eq!(check(&[Style::StraightBourbon], "90", None), []);
        assert_eq!(check(&[Style::BottledInBond], "100", None), []);
    }

    #[test]
    fn story_a_1_other_styles_have_no_age_or_100_proof_rule() {
        let others = [
            Style::Bourbon,
            Style::Wheated,
            Style::HighRye,
            Style::SmallBatch,
            Style::SingleBarrel,
            Style::CaskStrength,
        ];
        assert_eq!(check(&others, "80", Some(1)), []);
    }

    #[test]
    fn story_a_1_every_broken_rule_is_listed() {
        let broken = check(&[Style::StraightBourbon, Style::BottledInBond], "79", Some(1));
        assert_eq!(
            broken,
            [
                BourbonUnder80Proof,
                StraightUnder2Years,
                BondedNot100Proof,
                BondedUnder4Years
            ]
        );
        assert_eq!(
            broken.iter().map(|rule| rule.field()).collect::<Vec<_>>(),
            ["proof", "age_years", "proof", "age_years"]
        );
        assert_eq!(broken[0].to_string(), "Bourbon is bottled at 80 proof or higher.");
    }
}

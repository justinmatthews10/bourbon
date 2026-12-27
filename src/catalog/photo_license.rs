//! Creative Commons asks everyone who shows a photo to link to its license.

/// The page that explains a license written like "CC BY-SA 4.0" or "CC0 1.0". `None` for any other license, such as a
/// producer's written permission.
pub fn license_url(license: &str) -> Option<String> {
    let mut words = license.split_whitespace();
    let (terms, version) = match (words.next()?, words.next()?, words.next(), words.next()) {
        ("CC0", "1.0", None, None) => ("publicdomain/zero", "1.0"),
        ("CC", terms, Some(version), None) => (
            match terms {
                "BY" => "licenses/by",
                "BY-SA" => "licenses/by-sa",
                _ => return None,
            },
            version,
        ),
        _ => return None,
    };

    ["1.0", "2.0", "2.5", "3.0", "4.0"]
        .contains(&version)
        .then(|| format!("https://creativecommons.org/{terms}/{version}/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn story_2_1_creative_commons_licenses_have_a_page() {
        for (license, page) in [
            ("CC BY 2.0", "licenses/by/2.0/"),
            ("CC BY-SA 4.0", "licenses/by-sa/4.0/"),
            ("CC0 1.0", "publicdomain/zero/1.0/"),
        ] {
            assert_eq!(
                license_url(license),
                Some(format!("https://creativecommons.org/{page}"))
            );
        }
    }

    #[test]
    fn story_2_1_other_licenses_have_no_page() {
        for license in [
            "",
            "CC",
            "CC0",
            "CC BY",
            "CC BY 9.9",
            "CC BY ../x",
            "CC BY-NC 4.0",
            "CC BY 4.0 or later",
            "CC0 1.0 or later",
            "Used with written permission",
        ] {
            assert_eq!(license_url(license), None, "{license}");
        }
    }
}

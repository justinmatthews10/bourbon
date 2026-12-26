//! One drafted bourbon, read from a JSON file. The format is described in `data/seed/catalog-drafts/README.md`.

use laravel::numeric::Decimal;
use laravel::prelude::*;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::catalog::label_rules::broken_rules;
use crate::models::{PriceRange, ReleaseKind, Style};

const NAME_LENGTH: usize = 255;
const DESCRIPTION_LENGTH: usize = 1000;

#[derive(Debug)]
pub struct DraftFile {
    pub name: String,
    pub brand: String,
    pub distillery: String,
    pub styles: Vec<Style>,
    pub proof: Decimal,
    /// `None` means no age statement.
    pub age_years: Option<i16>,
    /// `None` means undisclosed.
    pub mashbill: Option<Mashbill>,
    pub price_range: PriceRange,
    pub description: String,
    pub aliases: Vec<String>,
    pub releases: Vec<DraftRelease>,
    pub sources: Vec<String>,
    /// The file as written, to tell later whether it changed.
    pub content: Value,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mashbill {
    pub corn: i16,
    pub rye: i16,
    pub wheat: i16,
    pub barley: i16,
}

#[derive(Debug)]
pub struct DraftRelease {
    pub kind: ReleaseKind,
    pub label: String,
    pub proof: Option<Decimal>,
}

impl DraftFile {
    /// Returns every problem in the file, not only the first.
    pub fn parse(json: &str) -> Result<Self, Vec<String>> {
        let content: Value =
            serde_json::from_str(json).map_err(|error| vec![format!("This isn't valid JSON: {error}.")])?;
        let mut problems = Vec::new();

        match Self::read(&content, &mut problems) {
            Some(draft) if problems.is_empty() => Ok(draft),
            _ => Err(problems),
        }
    }

    fn read(content: &Value, problems: &mut Vec<String>) -> Option<Self> {
        let mut fields = Fields::of(content, "", problems)?;
        let name = fields.text("name", NAME_LENGTH);
        let brand = fields.text("brand", NAME_LENGTH);
        let distillery = fields.text("distillery", NAME_LENGTH);
        let styles = fields.styles();
        let proof = fields.required("proof").and_then(|value| fields.proof(value));
        let age_years = fields.age();
        let mashbill = fields.mashbill();
        let price_range = fields.choice("price_range");
        let description = fields.text("description", DESCRIPTION_LENGTH);
        let aliases = fields.aliases();
        let releases = fields.releases();
        let sources = fields.sources();
        fields.reject_unknown();

        let draft = Self {
            name: name?,
            brand: brand?,
            distillery: distillery?,
            styles: styles?,
            proof: proof?,
            age_years: age_years?,
            mashbill: mashbill?,
            price_range: price_range?,
            description: description?,
            aliases: aliases?,
            releases: releases?,
            sources: sources?,
            content: content.clone(),
        };
        draft.check_label(problems);
        Some(draft)
    }

    fn check_label(&self, problems: &mut Vec<String>) {
        let corn = self.mashbill.as_ref().map(|mashbill| mashbill.corn);
        let broken = broken_rules(&self.styles, &self.proof, self.age_years, corn);
        for rule in &broken {
            let field = match rule.field() {
                "age_years" => "age",
                "corn_percent" => "mashbill.corn",
                field => field,
            };
            problems.push(format!("{field}: {rule}"));
        }
        for (index, release) in self.releases.iter().enumerate() {
            let Some(proof) = &release.proof else { continue };
            for rule in broken_rules(&self.styles, proof, self.age_years, corn) {
                if rule.field() == "proof" {
                    problems.push(format!("releases[{index}].proof: {rule}"));
                }
            }
        }
    }
}

/// Reads one JSON object field by field, noting each problem and carrying on.
struct Fields<'a> {
    left: Map<String, Value>,
    path: String,
    problems: &'a mut Vec<String>,
}

impl<'a> Fields<'a> {
    fn of(value: &Value, path: &str, problems: &'a mut Vec<String>) -> Option<Self> {
        let Some(object) = value.as_object() else {
            let place = if path.is_empty() { "The file" } else { path };
            problems.push(format!("{place} must be an object, written in {{ }}."));
            return None;
        };
        Some(Self {
            left: object.clone(),
            path: if path.is_empty() {
                String::new()
            } else {
                format!("{path}.")
            },
            problems,
        })
    }

    fn problem<T>(&mut self, field: &str, message: impl AsRef<str>) -> Option<T> {
        self.problems
            .push(format!("{}{field}: {}", self.path, message.as_ref()));
        None
    }

    fn required(&mut self, field: &str) -> Option<Value> {
        match self.left.remove(field) {
            Some(value) => Some(value),
            None => self.problem(field, "This is missing."),
        }
    }

    fn text(&mut self, field: &str, longest: usize) -> Option<String> {
        let value = self.required(field)?;
        self.check_text(field, &value, longest)
    }

    fn check_text(&mut self, field: &str, value: &Value, longest: usize) -> Option<String> {
        let Some(text) = value.as_str().map(str::trim) else {
            return self.problem(field, "This must be text.");
        };
        if !text.chars().any(|c| c.is_ascii_alphanumeric()) {
            return self.problem(field, "This needs at least one letter or number.");
        }
        if text.chars().any(char::is_control) {
            return self.problem(field, "Keep this on one line, with no tabs.");
        }
        if text.chars().count() > longest {
            return self.problem(field, format!("Keep this to {longest} characters."));
        }
        Some(text.to_owned())
    }

    fn choice<T: DeserializeOwned + Enum + Serialize>(&mut self, field: &str) -> Option<T> {
        let value = self.required(field)?;
        self.check_choice(field, value)
    }

    fn check_choice<T: DeserializeOwned + Enum + Serialize>(&mut self, field: &str, value: Value) -> Option<T> {
        let written = value.to_string();
        serde_json::from_value(value).ok().or_else(|| {
            let choices: Vec<_> = T::VARIANTS.iter().map(|choice| json_text(choice)).collect();
            self.problem(field, format!("{written} isn't one of {}.", choices.join(", ")))
        })
    }

    fn list(&mut self, field: &str) -> Option<Vec<Value>> {
        match self.left.remove(field) {
            None => Some(Vec::new()),
            Some(Value::Array(items)) => Some(items),
            Some(_) => self.problem(field, "This must be a list, written in [ ]."),
        }
    }

    fn styles(&mut self) -> Option<Vec<Style>> {
        let items = self.list("styles")?;
        if items.is_empty() {
            return self.problem("styles", "List at least one style.");
        }
        let count = items.len();
        let mut styles = Vec::new();
        for item in items {
            let Some(style) = self.check_choice("styles", item) else {
                continue;
            };
            if styles.contains(&style) {
                self.problem::<()>("styles", format!("{} is listed twice.", json_text(&style)));
            } else {
                styles.push(style);
            }
        }
        (styles.len() == count).then_some(styles)
    }

    fn proof(&mut self, value: Value) -> Option<Decimal> {
        let proof = match &value {
            Value::Number(_) => serde_json::from_value::<Decimal>(value).ok(),
            _ => None,
        };
        let Some(proof) = proof else {
            return self.problem("proof", "This must be a number, such as 90 or 114.3.");
        };
        if proof <= Decimal::from(0) || proof > Decimal::from(200) {
            return self.problem("proof", "This must be above 0 and at most 200.");
        }
        // The database would round it, possibly to a number the label rules treat differently.
        if proof.normalized().fractional_digit_count() > 2 {
            return self.problem("proof", "Use at most 2 decimal places.");
        }
        Some(proof)
    }

    fn whole_number(&mut self, field: &str, value: &Value, lowest: i16, highest: i16) -> Option<i16> {
        match value.as_i64().and_then(|number| i16::try_from(number).ok()) {
            Some(number) if (lowest..=highest).contains(&number) => Some(number),
            _ => self.problem(
                field,
                format!("This must be a whole number from {lowest} to {highest}."),
            ),
        }
    }

    fn age(&mut self) -> Option<Option<i16>> {
        match self.required("age")? {
            Value::String(text) if text == "NAS" => Some(None),
            value @ Value::Number(_) => self.whole_number("age", &value, 1, 50).map(Some),
            _ => self.problem(
                "age",
                "This must be a number of years, or \"NAS\" for no age statement.",
            ),
        }
    }

    fn mashbill(&mut self) -> Option<Option<Mashbill>> {
        let value = self.required("mashbill")?;
        if value == "undisclosed" {
            return Some(None);
        }
        if !value.is_object() {
            return self.problem(
                "mashbill",
                "This must be the four grain percentages, or \"undisclosed\".",
            );
        }
        let mut grains = Fields::of(&value, &format!("{}mashbill", self.path), self.problems)?;
        let [corn, rye, wheat, barley] = ["corn", "rye", "wheat", "barley"].map(|grain| {
            let value = grains.required(grain)?;
            grains.whole_number(grain, &value, 0, 100)
        });
        grains.reject_unknown();

        let mashbill = Mashbill {
            corn: corn?,
            rye: rye?,
            wheat: wheat?,
            barley: barley?,
        };
        if mashbill.corn + mashbill.rye + mashbill.wheat + mashbill.barley > 100 {
            return self.problem("mashbill", "The grains add up to more than 100%.");
        }
        Some(Some(mashbill))
    }

    fn aliases(&mut self) -> Option<Vec<String>> {
        let items = self.list("aliases")?;
        items
            .iter()
            .enumerate()
            .map(|(index, item)| self.check_text(&format!("aliases[{index}]"), item, NAME_LENGTH))
            .collect::<Vec<_>>()
            .into_iter()
            .collect()
    }

    fn releases(&mut self) -> Option<Vec<DraftRelease>> {
        let items = self.list("releases")?;
        items
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let mut fields = Fields::of(item, &format!("releases[{index}]"), self.problems)?;
                let kind = fields.choice("kind");
                let label = fields.text("label", NAME_LENGTH);
                let proof = match fields.left.remove("proof") {
                    Some(value) => fields.proof(value).map(Some),
                    None => Some(None),
                };
                fields.reject_unknown();
                Some(DraftRelease {
                    kind: kind?,
                    label: label?,
                    proof: proof?,
                })
            })
            .collect::<Vec<_>>()
            .into_iter()
            .collect()
    }

    fn sources(&mut self) -> Option<Vec<String>> {
        let items = self.list("sources")?;
        if items.is_empty() {
            return self.problem("sources", "List the web pages this draft came from.");
        }
        let mut sources = Vec::new();
        for (index, item) in items.iter().enumerate() {
            match item.as_str().filter(|text| is_web_address(text)) {
                Some(address) => sources.push(address.to_owned()),
                None => {
                    self.problem::<()>(
                        &format!("sources[{index}]"),
                        "This must be a web address starting with https:// or http://.",
                    );
                }
            }
        }
        (sources.len() == items.len()).then_some(sources)
    }

    fn reject_unknown(mut self) {
        for field in std::mem::take(&mut self.left).keys() {
            self.problem::<()>(field, "This field isn't part of the format.");
        }
    }
}

pub fn is_web_address(text: &str) -> bool {
    text.strip_prefix("https://")
        .or_else(|| text.strip_prefix("http://"))
        .is_some_and(|rest| !rest.is_empty() && !text.chars().any(|c| c.is_whitespace() || c.is_control()))
}

fn json_text(value: &impl Serialize) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|value| value.as_str().map(ToOwned::to_owned))
        .unwrap_or_default()
}

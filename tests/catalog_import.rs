use std::fs;
use std::path::{Path, PathBuf};

use app::models::{Product, ProductStatus, ReleaseKind, Style, Submission};
use laravel::db;
use laravel::model::update;
use laravel::prelude::*;
use laravel::testing::TestCommand;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/catalog-drafts");

/// A folder of draft files that is removed when the test ends.
struct Drafts(PathBuf);

impl Drafts {
    fn new(test: &str) -> Self {
        let folder = std::env::temp_dir().join(format!("bourbon-{test}-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        Self(folder)
    }

    fn write(&self, name: &str, content: impl ToString) -> &Self {
        fs::write(self.0.join(name), content.to_string()).unwrap();
        self
    }
}

impl Drop for Drafts {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn import(app: &Application, folder: impl AsRef<Path>) -> TestCommand {
    app.command_args(["catalog:import", folder.as_ref().to_str().unwrap()])
}

/// The complete fixture with some fields replaced.
fn draft(changes: Value) -> Value {
    let text = fs::read_to_string(format!("{FIXTURES}/copper-lantern-bonded.json")).unwrap();
    let mut draft: Value = serde_json::from_str(&text).unwrap();
    for (field, value) in changes.as_object().unwrap() {
        draft[field] = value.clone();
    }
    draft
}

#[laravel::test]
async fn story_a_1_import_creates_drafts(app: Application) -> laravel::Result<()> {
    import(&app, FIXTURES)
        .await
        .assert_successful()
        .assert_output_contains("Imported 3 as drafts. Already there: 0. With problems: 0.");

    let products = Product::query()
        .with((Product::aliases, Product::releases, Product::submission))
        .order_by(Product::name)
        .get()
        .await?;
    assert_eq!(products.len(), 3);
    for product in &products {
        assert_eq!(product.status, ProductStatus::Draft);
        assert_eq!(product.availability, None);
    }

    let [bonded, barrel_proof, wheated] = &products[..] else {
        panic!()
    };
    assert_eq!(bonded.name, "Copper Lantern Bonded");
    assert_eq!(bonded.brand, "Copper Lantern");
    assert_eq!(bonded.distillery_name, "Made-Up Hollow Distillery");
    assert_eq!(
        *bonded.styles,
        [Style::StraightBourbon, Style::BottledInBond, Style::HighRye]
    );
    assert_eq!(bonded.proof, "100".parse()?);
    assert_eq!(bonded.age_years, Some(4));
    let grains = |product: &Product| {
        [
            product.corn_percent,
            product.rye_percent,
            product.wheat_percent,
            product.barley_percent,
        ]
    };
    assert_eq!(grains(bonded), [Some(60), Some(28), Some(0), Some(12)]);
    assert_eq!(serde_json::to_value(bonded.price_range)?, "$$");
    assert!(bonded.description.as_ref().unwrap().starts_with("A made-up bourbon"));
    let aliases: Vec<_> = bonded.aliases.iter().map(|alias| alias.name.as_str()).collect();
    assert_eq!(aliases, ["Copper Lantern BiB", "CL Bonded"]);
    let submission = bonded.submission.as_ref().unwrap();
    assert_eq!(submission.draft_file.as_deref(), Some("copper-lantern-bonded.json"));
    assert_eq!(submission.submitter_id, None);
    assert_eq!(submission.sources.len(), 2);
    assert_eq!(submission.proposed, draft(json!({})));

    assert_eq!(barrel_proof.proof, "114.35".parse()?);
    assert_eq!(barrel_proof.age_years, None);
    assert_eq!(grains(barrel_proof), [None; 4]);
    let batch = &barrel_proof.releases[0];
    assert_eq!((batch.kind, batch.label.as_str()), (ReleaseKind::Batch, "Batch 1"));
    assert_eq!(batch.proof, Some("121.4".parse()?));
    assert_eq!(bonded.releases[0].proof, None);

    assert!(wheated.aliases.is_empty() && wheated.releases.is_empty());
    Ok(())
}

#[laravel::test]
async fn story_a_1_import_twice_changes_nothing(app: Application) -> laravel::Result<()> {
    import(&app, FIXTURES).await.assert_successful();
    let mut edited = Product::first_where(Product::name.eq("Quiet Creek Wheated"))
        .await?
        .unwrap();
    update!(edited {
        name: "Fixed by the admin",
        status: ProductStatus::Rejected
    })
    .await?;

    import(&app, FIXTURES)
        .await
        .assert_successful()
        .assert_output_contains("Imported 0 as drafts. Already there: 3. With problems: 0.")
        .assert_error_output_missing("changed");

    assert_eq!(Product::query().count().await?, 3);
    let edited = edited.fresh().await?.unwrap();
    assert_eq!(edited.name, "Fixed by the admin");
    assert_eq!(edited.status, ProductStatus::Rejected);
    Ok(())
}

#[laravel::test]
async fn story_a_1_import_reports_a_file_changed_later(app: Application) -> laravel::Result<()> {
    let drafts = Drafts::new("changed");
    drafts.write("one.json", draft(json!({})));
    import(&app, &drafts.0).await.assert_successful();

    drafts.write("one.json", draft(json!({ "description": "Different words." })));
    import(&app, &drafts.0)
        .await
        .assert_successful()
        .assert_output_contains("Already there: 1.")
        .assert_error_output_contains("one.json: This file changed after it was imported.");

    let product = Product::query().first_or_fail().await?;
    assert_ne!(product.description.as_deref(), Some("Different words."));
    Ok(())
}

#[laravel::test]
async fn story_a_1_import_reports_every_problem_and_keeps_the_good_files(app: Application) -> laravel::Result<()> {
    let drafts = Drafts::new("problems");
    drafts
        .write("README.md", "Not a draft.")
        .write(".hidden", "Not a draft.")
        .write("broken.json", "{ \"name\": ")
        .write("list.json", "[]")
        .write("misnamed.jsn", "{}")
        .write(
            "many.json",
            json!({
                "name": " ",
                "brand": 7,
                "distillery": "Two\nlines",
                "styles": ["rye", "wheated", "wheated"],
                "proof": "90",
                "age": "old",
                "mashbill": { "corn": 101, "rye": 0, "wheat": 0, "oats": 3 },
                "price_range": "cheap",
                "description": "x".repeat(1001),
                "aliases": ["Fine", ""],
                "releases": [{ "kind": "vintage", "label": "2020", "proof": 0 }, 5],
                "sources": ["ftp://example.test", "https://example.test/a b", "https://"],
                "availability": "wide"
            }),
        )
        .write("good.json", draft(json!({})));

    let run = import(&app, &drafts.0).await;
    run.assert_exit_code(1)
        .assert_output_contains("Imported 1 as drafts. Already there: 0. With problems: 4.")
        .assert_error_output_missing("README")
        .assert_error_output_missing(".hidden");
    for problem in [
        "broken.json: This isn't valid JSON",
        "list.json: The file must be an object, written in { }.",
        "misnamed.jsn: Only .json files belong in this folder.",
        "many.json: name: This needs at least one letter or number.",
        "many.json: brand: This must be text.",
        "many.json: distillery: Keep this on one line, with no tabs.",
        "many.json: styles: \"rye\" isn't one of bourbon, straight_bourbon,",
        "many.json: styles: wheated is listed twice.",
        "many.json: proof: This must be a number, such as 90 or 114.3.",
        "many.json: age: This must be a number of years, or \"NAS\" for no age statement.",
        "many.json: mashbill.corn: This must be a whole number from 0 to 100.",
        "many.json: mashbill.barley: This is missing.",
        "many.json: mashbill.oats: This field isn't part of the format.",
        "many.json: price_range: \"cheap\" isn't one of $, $$, $$$, $$$$.",
        "many.json: description: Keep this to 1000 characters.",
        "many.json: aliases[1]: This needs at least one letter or number.",
        "many.json: releases[0].kind: \"vintage\" isn't one of batch, year, pick.",
        "many.json: releases[0].proof: This must be above 0 and at most 200.",
        "many.json: releases[1] must be an object",
        "many.json: sources[0]: This must be a web address",
        "many.json: sources[1]: This must be a web address",
        "many.json: sources[2]: This must be a web address",
        "many.json: availability: This field isn't part of the format.",
    ] {
        run.assert_error_output_contains(problem);
    }
    let names = Product::query().pluck(Product::name).await?;
    assert_eq!(names, ["Copper Lantern Bonded"]);
    Ok(())
}

#[laravel::test]
async fn story_a_1_import_lists_every_missing_field(app: Application) -> laravel::Result<()> {
    let drafts = Drafts::new("missing");
    drafts.write("empty.json", "{}");
    let run = import(&app, &drafts.0).await;
    run.assert_exit_code(1);
    for field in [
        "name",
        "brand",
        "distillery",
        "proof",
        "age",
        "mashbill",
        "price_range",
        "description",
    ] {
        run.assert_error_output_contains(&format!("empty.json: {field}: This is missing."));
    }
    run.assert_error_output_contains("empty.json: styles: List at least one style.")
        .assert_error_output_contains("empty.json: sources: List the web pages this draft came from.")
        .assert_error_output_missing("aliases")
        .assert_error_output_missing("releases");
    Ok(())
}

#[laravel::test]
async fn story_a_1_import_checks_the_label_rules(app: Application) -> laravel::Result<()> {
    let drafts = Drafts::new("rules");
    drafts
        .write(
            "bonded.json",
            draft(json!({ "proof": 99.99, "age": 3, "releases": [] })),
        )
        .write(
            "weak.json",
            draft(json!({ "styles": ["bourbon"], "proof": 79.9, "releases": [] })),
        )
        .write(
            "release.json",
            draft(json!({
                "styles": ["straight_bourbon"],
                "age": 1,
                "releases": [
                    { "kind": "batch", "label": "A", "proof": 80 },
                    { "kind": "batch", "label": "B", "proof": 79.9 }
                ]
            })),
        );

    let run = import(&app, &drafts.0).await;
    run.assert_exit_code(1)
        .assert_error_output_contains("bonded.json: proof: Bottled-in-bond is exactly 100 proof.")
        .assert_error_output_contains("bonded.json: age: Bottled-in-bond is at least 4 years old.")
        .assert_error_output_contains("weak.json: proof: Bourbon is bottled at 80 proof or higher.")
        .assert_error_output_contains("release.json: age: Straight bourbon is at least 2 years old.")
        .assert_error_output_contains("release.json: releases[1].proof: Bourbon is bottled at 80 proof or higher.")
        .assert_error_output_missing("releases[0]")
        .assert_error_output_missing("releases[1].age");
    assert_eq!(Product::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn story_a_1_import_checks_number_limits(app: Application) -> laravel::Result<()> {
    let good = Drafts::new("limits-good");
    let plain = |name: &str, mut changes: Value| {
        changes["name"] = json!(name);
        changes["styles"] = json!(["bourbon"]);
        changes["aliases"] = json!([]);
        changes["releases"] = json!([]);
        draft(changes)
    };
    good.write("a.json", plain("A", json!({ "proof": 200, "age": 1 })))
        .write("b.json", plain("B", json!({ "proof": 100.25, "age": 50 })))
        .write(
            "c.json",
            plain(
                "C",
                json!({ "mashbill": { "corn": 100, "rye": 0, "wheat": 0, "barley": 0 } }),
            ),
        )
        .write(
            "d.json",
            plain("D", json!({ "description": "x".repeat(1000), "name": "D" })),
        );
    import(&app, &good.0).await.assert_successful();

    let bad = Drafts::new("limits-bad");
    bad.write("a.json", plain("E", json!({ "proof": 200.01, "age": 0 })))
        .write("b.json", plain("F", json!({ "proof": 99.999, "age": 51 })))
        .write("c.json", plain("G", json!({ "proof": 0, "age": 4.5 })))
        .write(
            "d.json",
            plain(
                "H",
                json!({ "mashbill": { "corn": 90, "rye": 11, "wheat": 0, "barley": 0 } }),
            ),
        );
    let run = import(&app, &bad.0).await;
    run.assert_exit_code(1);
    for problem in [
        "a.json: proof: This must be above 0 and at most 200.",
        "a.json: age: This must be a whole number from 1 to 50.",
        "b.json: proof: Use at most 2 decimal places.",
        "b.json: age: This must be a whole number from 1 to 50.",
        "c.json: proof: This must be above 0 and at most 200.",
        "c.json: age: This must be a whole number from 1 to 50.",
        "d.json: mashbill: The grains add up to more than 100%.",
    ] {
        run.assert_error_output_contains(problem);
    }
    Ok(())
}

#[laravel::test]
async fn story_a_1_import_refuses_duplicates(app: Application) -> laravel::Result<()> {
    let drafts = Drafts::new("duplicates");
    drafts
        .write("1.json", draft(json!({})))
        .write(
            "2.json",
            draft(json!({ "name": "copper lantern  BONDED", "aliases": [] })),
        )
        .write("3.json", draft(json!({ "name": "Other", "aliases": ["O.K.", "OK"] })))
        .write(
            "4.json",
            draft(json!({ "name": "Another", "aliases": [], "releases": [
            { "kind": "year", "label": "2025" }, { "kind": "year", "label": "2025" }
        ] })),
        );

    let run = import(&app, &drafts.0).await;
    run.assert_exit_code(1)
        .assert_error_output_contains("2.json: This looks like Copper Lantern Bonded by Copper Lantern")
        .assert_error_output_contains("3.json: Two of its aliases, or two of its releases, are the same.")
        .assert_error_output_contains("4.json: Two of its aliases, or two of its releases, are the same.");
    // A refused file leaves nothing half-saved.
    assert_eq!(Product::query().count().await?, 1);
    assert_eq!(Submission::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn story_a_1_import_counts_every_grain(app: Application) -> laravel::Result<()> {
    let drafts = Drafts::new("grains");
    for (name, corn, rye, wheat, barley) in [("rye", 70, 31, 0, 0), ("wheat", 70, 0, 31, 0), ("barley", 70, 0, 0, 31)] {
        let mashbill = json!({ "corn": corn, "rye": rye, "wheat": wheat, "barley": barley });
        drafts.write(&format!("{name}.json"), draft(json!({ "mashbill": mashbill })));
    }
    let run = import(&app, &drafts.0).await;
    for name in ["rye", "wheat", "barley"] {
        run.assert_error_output_contains(&format!("{name}.json: mashbill: The grains add up to more than 100%."));
    }
    Ok(())
}

#[laravel::test]
async fn story_a_1_import_stops_on_a_database_failure(app: Application) -> laravel::Result<()> {
    db::query!("alter table releases add constraint refuse_all check (false)")
        .statement()
        .await?;
    let run = import(&app, FIXTURES).await;
    // Test databases are reused, so take it off again before anything can fail.
    db::query!("alter table releases drop constraint refuse_all")
        .statement()
        .await?;

    run.assert_failed()
        .assert_error_output_contains("refuse_all")
        .assert_error_output_missing("are the same");
    assert_eq!(Product::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn story_a_1_import_needs_the_folder(app: Application) {
    import(&app, "/no/such/folder")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("Can't read the folder /no/such/folder");
}

#[laravel::test]
async fn story_a_1_import_reads_the_seed_folder_by_default(app: Application) {
    app.command("catalog:import").await.assert_successful();
}

#[laravel::test]
async fn story_a_1_import_refuses_too_little_corn(app: Application) -> laravel::Result<()> {
    let drafts = Drafts::new("corn");
    let mashbill = |corn: i16| json!({ "mashbill": { "corn": corn, "rye": 30, "wheat": 0, "barley": 10 } });
    drafts
        .write("low.json", draft(mashbill(50)))
        .write("enough.json", draft(mashbill(51)));

    import(&app, &drafts.0)
        .await
        .assert_exit_code(1)
        .assert_output_contains("Imported 1 as drafts. Already there: 0. With problems: 1.")
        .assert_error_output_contains("low.json: mashbill.corn: Bourbon is made from at least 51% corn.");
    Ok(())
}

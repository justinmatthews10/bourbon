use app::catalog::label_rules::broken_rules;
use app::models::Product;
use laravel::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn story_2_1_sample_bourbons_follow_the_label_rules(_app: Application) -> laravel::Result<()> {
    app::seeders::catalog().await?;
    let samples = Product::query().with(Product::releases).get().await?;
    assert!(samples.len() > 20);
    for sample in samples {
        let proofs = sample.releases.iter().filter_map(|release| release.proof.as_ref());
        for proof in proofs.chain([&sample.proof]) {
            let broken = broken_rules(&sample.styles, proof, sample.age_years, sample.corn_percent);
            assert_eq!(broken, [], "{}", sample.name);
        }
    }
    Ok(())
}

use app::models::User;
use laravel::prelude::*;
use laravel::testing::prelude::*;

const PAGES: [(&str, &str); 2] = [("/privacy", "Privacy"), ("/terms", "Terms")];

#[laravel::test]
async fn privacy_and_terms_open_for_everyone(app: Application) -> laravel::Result<()> {
    let person = User::factory().create().await?;

    for (address, component) in PAGES {
        app.get(address).await.assert_ok().assert_inertia().component(component);
        app.get(address)
            .acting_as(&person)
            .await
            .assert_ok()
            // It holds the name of whoever is logged in.
            .assert_header("cache-control", "no-store")
            .assert_inertia()
            .component(component);
    }
    Ok(())
}

#[laravel::test]
async fn privacy_and_terms_show_the_contact_address_that_is_set() {
    for (setting, shown) in [("", None), ("hello@example.test", Some("hello@example.test"))] {
        let app = app::testing::configure().with_env("CONTACT_EMAIL", setting).create();

        for (address, _) in PAGES {
            app.get(address).await.assert_inertia().equals("contact", shown);
        }
    }
}

use laravel::prelude::*;
use laravel::testing::{TestResponse, prelude::*};

const PLAIN: &str = "<html lang=\"en\" class=\"\">";

#[laravel::test]
async fn story_0_5_pages_open_in_the_chosen_colors(app: Application) {
    for theme in ["light", "dark"] {
        let html = format!("<html lang=\"en\" class=\"{theme}\">");
        // Logged out too, and on an address that doesn't exist.
        app.get("/login")
            .cookie("theme", theme)
            .await
            .assert_ok()
            .assert_see_html(&html);
        app.get("/nowhere")
            .cookie("theme", theme)
            .await
            .assert_not_found()
            .assert_see_html(&html);
    }
}

#[laravel::test]
async fn story_0_5_without_a_choice_the_device_decides(app: Application) {
    let page = app.get("/login").await;
    page.assert_ok().assert_see_html(PLAIN);
    assert_eq!(theme_cookie(&page), None);

    // The browser can send anything.
    for unknown in ["system", "", "dark\"><script>"] {
        let page = app.get("/login").cookie("theme", unknown).await;
        page.assert_ok().assert_see_html(PLAIN);
        assert_eq!(theme_cookie(&page), None);
    }
}

#[laravel::test]
async fn story_0_5_the_choice_is_kept_for_longer_than_safari_keeps_a_scripts_cookie(app: Application) {
    let page = app.get("/login").cookie("theme", "dark").await;
    let cookie = theme_cookie(&page).unwrap_or_default();
    assert!(cookie.starts_with("theme=dark;"), "{cookie}");
    assert!(cookie.contains("Max-Age=34560000"), "{cookie}");
    assert!(cookie.contains("Path=/"), "{cookie}");
    // The page changes it.
    assert!(!cookie.contains("HttpOnly"), "{cookie}");

    // An answer to an open page could arrive after another choice, and undo it.
    let visit = app
        .get("/login")
        .cookie("theme", "dark")
        .header("x-inertia", "true")
        .await;
    assert_eq!(theme_cookie(&visit), None);
}

fn theme_cookie(response: &TestResponse) -> Option<String> {
    let cookies = response.headers().get_all("set-cookie").iter();
    cookies
        .filter_map(|cookie| cookie.to_str().ok())
        .find(|cookie| cookie.starts_with("theme="))
        .map(str::to_owned)
}

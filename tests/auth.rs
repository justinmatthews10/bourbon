mod common;

use app::models::User;
use laravel::http::client;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::civil::Date;
use laravel::time::{Dates, ToSpan};
use sha1::{Digest, Sha1};

use common::{PASSWORD, user_with_password};

const EMAIL: &str = "sam@example.test";
const REGISTERED: &str = "That email is already registered. Log in instead.";
const NO_MATCH: &str = "That email and password don't match an account.";

/// Today where the 21+ rule is judged: US Eastern.
fn today() -> Date {
    laravel::now().in_tz("America/New_York").unwrap().date()
}

fn sign_up_form(born: Date, password: &str) -> Vec<(&'static str, String)> {
    vec![
        ("name", "Sam Porter".to_owned()),
        ("email", EMAIL.to_owned()),
        ("date_of_birth", born.to_string()),
        ("password", password.to_owned()),
    ]
}

fn adult_form() -> Vec<(&'static str, String)> {
    sign_up_form(today().minus(30.years()), PASSWORD)
}

fn with(mut form: Vec<(&'static str, String)>, name: &str, value: &str) -> Vec<(&'static str, String)> {
    for (field, current) in &mut form {
        if *field == name {
            *current = value.to_owned();
        }
    }
    form
}

fn sha1_hex(password: &str) -> String {
    Sha1::digest(password)
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect()
}

#[laravel::test]
async fn story_0_1_sign_up_lands_on_empty_shelf(app: Application) -> laravel::Result<()> {
    let _http = client::fake();
    let form = with(adult_form(), "email", "Sam@Example.TEST");

    let response = app.post("/register").form(form).await;
    let user = User::query().filter(User::email.eq(EMAIL)).first_or_fail().await?;
    response.assert_redirect_to("/shelf").assert_authenticated_as(&user);
    assert_eq!(user.date_of_birth, Some(today().minus(30.years())));

    app.get("/shelf")
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Shelf/Index")
        .equals("auth.user.name", "Sam Porter")
        .equals("auth.user.email", EMAIL)
        .missing("auth.user.date_of_birth")
        .missing("auth.user.password");
    Ok(())
}

#[laravel::test]
async fn story_0_1_second_device_sees_same_account(app: Application) -> laravel::Result<()> {
    user_with_password(EMAIL).await?;
    user_with_password("someone-else@example.test").await?;

    for _device in ["laptop", "phone"] {
        let login = app
            .post("/login")
            .form([("email", EMAIL), ("password", PASSWORD)])
            .await;
        login.assert_redirect_to("/shelf");
        app.get("/shelf")
            .with_cookies_from(&login)
            .await
            .assert_inertia()
            .equals("auth.user.email", EMAIL);
    }
    Ok(())
}

#[laravel::test]
async fn story_0_1_duplicate_email(app: Application) -> laravel::Result<()> {
    let _http = client::fake();
    user_with_password(EMAIL).await?;

    app.post("/register")
        .from("/register")
        .form(adult_form())
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_invalid_messages(&[("email", REGISTERED)])
        .assert_guest();
    assert_eq!(User::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn story_0_1_guest_sent_to_login_then_back(app: Application) -> laravel::Result<()> {
    user_with_password(EMAIL).await?;

    let guest = app.get("/shelf?sort=name").await;
    guest.assert_redirect_to("/login");
    app.post("/login")
        .with_cookies_from(&guest)
        .form([("email", EMAIL), ("password", PASSWORD)])
        .await
        .assert_redirect_contains("/shelf?sort=name");
    Ok(())
}

#[laravel::test]
async fn story_0_1_logged_in_user_skips_guest_pages(app: Application) -> laravel::Result<()> {
    let user = user_with_password(EMAIL).await?;

    for page in ["/", "/login", "/register"] {
        app.get(page).await.assert_ok();
        app.get(page).acting_as(&user).await.assert_redirect_to("/shelf");
    }
    Ok(())
}

#[laravel::test]
async fn story_0_1_date_of_birth_typos_get_a_plain_message(app: Application) {
    let _http = client::fake();

    for (born, message) in [
        (today().plus(1.day()), "That date's in the future."),
        (today(), "You must be 21 or older"),
        (today().minus(121.years()), "Check the year"),
    ] {
        app.post("/register")
            .form(sign_up_form(born, PASSWORD))
            .await
            .assert_invalid_messages(&[("date_of_birth", message)]);
    }
}

#[laravel::test]
async fn story_0_2_under_21_rejected(app: Application) -> laravel::Result<()> {
    let _http = client::fake();
    let turns_21_tomorrow = today().plus(1.day()).minus(21.years());

    app.post("/register")
        .form(sign_up_form(turns_21_tomorrow, PASSWORD))
        .await
        .assert_invalid_messages(&[("date_of_birth", "You must be 21 or older to use Bourbon Rack.")])
        .assert_guest();
    assert_eq!(User::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn story_0_2_turning_21_today_allowed(app: Application) {
    let _http = client::fake();
    // 02:00 UTC on June 2 is still June 1 in New York.
    app.travel_to("2026-06-02T02:00:00Z".parse::<laravel::time::Timestamp>().unwrap());

    let born = |date: &str| sign_up_form(date.parse().unwrap(), PASSWORD);
    app.post("/register")
        .form(born("2005-06-02"))
        .await
        .assert_invalid(&["date_of_birth"]);
    app.post("/register")
        .form(born("2005-06-01"))
        .await
        .assert_redirect_to("/shelf");
}

#[laravel::test]
async fn sec_password_min_12(app: Application) {
    let http = client::fake();

    app.post("/register")
        .form(sign_up_form(today().minus(30.years()), "elevenchars"))
        .await
        .assert_invalid_messages(&[("password", "at least 12 characters")])
        .assert_guest();
    http.assert_sent_count(0);
}

#[laravel::test]
async fn sec_password_no_composition_rules(app: Application) {
    let _http = client::fake();

    app.post("/register")
        .form(sign_up_form(today().minus(30.years()), "twelveletter"))
        .await
        .assert_redirect_to("/shelf");
}

#[laravel::test]
async fn sec_password_too_long_is_a_field_error(app: Application) {
    let _http = client::fake();

    app.post("/register")
        .form(sign_up_form(today().minus(30.years()), &"a".repeat(65)))
        .await
        .assert_invalid_messages(&[("password", "64 characters")]);
}

#[laravel::test]
async fn sec_password_breached_rejected(app: Application) {
    let hash = sha1_hex(PASSWORD);
    let list = format!("0018A45C4D1DEF81644B54AB7F969B88D65:3\r\n{}:42\r\n", &hash[5..]);
    let _http = client::fake().with("api.pwnedpasswords.com/range/*", list);

    app.post("/register")
        .form(adult_form())
        .await
        .assert_invalid_messages(&[("password", "data breach")])
        .assert_guest();
}

/// Only the start of the hash may leave the server, and padding rows (count 0) aren't breaches.
#[laravel::test]
async fn sec_password_only_hash_prefix_sent(app: Application) {
    let hash = sha1_hex(PASSWORD);
    let padding = format!("{}:0\r\n", &hash[5..]);
    let http = client::fake().with("api.pwnedpasswords.com/range/*", padding);

    app.post("/register")
        .form(adult_form())
        .await
        .assert_redirect_to("/shelf");

    http.assert_sent_count(1);
    let expected = format!("https://api.pwnedpasswords.com/range/{}", &hash[..5]);
    http.assert_sent(move |request| request.url() == expected && request.has_header("add-padding", "true"));
}

#[laravel::test]
async fn sec_password_check_outage_allows_sign_up(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with(
        "api.pwnedpasswords.com/*",
        client::sequence().push(client::failed_connection()).push(503),
    );

    for email in ["one@example.test", "two@example.test"] {
        let form = with(adult_form(), "email", email);
        app.post("/register").form(form).await.assert_redirect_to("/shelf");
    }
    assert_eq!(User::query().count().await?, 2);
    Ok(())
}

#[laravel::test]
async fn sec_login_same_message_for_unknown_email(app: Application) -> laravel::Result<()> {
    user_with_password(EMAIL).await?;

    for email in [EMAIL, "nobody@example.test"] {
        app.post("/login")
            .form([("email", email), ("password", "not the password")])
            .await
            .assert_invalid_messages(&[("email", NO_MATCH)])
            .assert_guest();
    }
    Ok(())
}

#[laravel::test]
async fn sec_login_throttled(app: Application) -> laravel::Result<()> {
    user_with_password(EMAIL).await?;
    let log_in = async |email: &'static str, password: &'static str| {
        app.post("/login")
            .form([("email", email), ("password", password)])
            .await
    };

    // An unknown email locks in the same way, so the lock doesn't reveal who has an account.
    for email in [EMAIL, "nobody@example.test"] {
        for _ in 0..5 {
            log_in(email, "not the password")
                .await
                .assert_invalid_messages(&[("email", NO_MATCH)]);
        }
        log_in(email, PASSWORD)
            .await
            .assert_invalid_messages(&[("email", "Too many")])
            .assert_guest();
    }

    app.travel(1.minute());
    log_in(EMAIL, PASSWORD).await.assert_redirect_to("/shelf");
    Ok(())
}

/// Five tries a minute means a new one every 12 seconds.
#[laravel::test]
async fn sec_login_throttled_says_how_long_to_wait(app: Application) {
    app.freeze_time();
    let log_in = async || {
        app.post("/login")
            .form([("email", EMAIL), ("password", "not the password")])
            .await
    };

    for _ in 0..5 {
        log_in().await.assert_invalid_messages(&[("email", NO_MATCH)]);
    }
    log_in()
        .await
        .assert_invalid_messages(&[("email", "Too many tries. Try again in 12 seconds.")]);

    app.travel(11.seconds());
    log_in()
        .await
        .assert_invalid_messages(&[("email", "Too many tries. Try again in 1 second.")]);
    app.travel(1.second());
    log_in().await.assert_invalid_messages(&[("email", NO_MATCH)]);
}

/// Trying one password on many accounts gets past the per-account limit.
#[laravel::test]
async fn sec_login_throttled_across_accounts(app: Application) {
    let attempt = async |number: usize| {
        let email = format!("person{number}@example.test");
        app.post("/login")
            .form([("email", email.as_str()), ("password", PASSWORD)])
            .await
    };
    for number in 0..30 {
        attempt(number).await.assert_redirect();
    }
    attempt(30).await.assert_status(429);
}

#[laravel::test]
async fn sec_register_throttled(app: Application) {
    let _http = client::fake();
    for _ in 0..20 {
        app.post("/register").await.assert_redirect();
    }
    app.post("/register").await.assert_status(429);
}

/// A session planted before login must not become a logged-in one.
#[laravel::test]
async fn sec_session_new_id_on_login(app: Application) -> laravel::Result<()> {
    user_with_password(EMAIL).await?;

    let before = app.get("/login").await;
    let login = app
        .post("/login")
        .with_cookies_from(&before)
        .form([("email", EMAIL), ("password", PASSWORD)])
        .await;

    app.get("/shelf").with_cookies_from(&login).await.assert_ok();
    app.get("/shelf")
        .with_cookies_from(&before)
        .await
        .assert_redirect_to("/login");
    Ok(())
}

#[laravel::test]
async fn sec_session_logout_invalidates(app: Application) -> laravel::Result<()> {
    user_with_password(EMAIL).await?;
    let login = app
        .post("/login")
        .form([("email", EMAIL), ("password", PASSWORD)])
        .await;

    app.post("/logout")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/");

    app.get("/shelf")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/login");
    Ok(())
}

/// The other tests keep sessions in memory. Here the setting is missing, and the database must still hold them.
fn app_without_session_setting() -> Application {
    app::testing::configure().with_envs([("SESSION_DRIVER", "")]).create()
}

#[laravel::test(app = app_without_session_setting)]
async fn sec_copied_login_ends_with_logout_without_a_setting(app: Application) -> laravel::Result<()> {
    user_with_password(EMAIL).await?;
    let login = app
        .post("/login")
        .form([("email", EMAIL), ("password", PASSWORD)])
        .await;
    app.get("/shelf").with_cookies_from(&login).await.assert_ok();

    app.post("/logout").with_cookies_from(&login).await;

    app.get("/shelf")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/login");
    Ok(())
}

#[laravel::test]
async fn sec_register_ignores_role(app: Application) -> laravel::Result<()> {
    let _http = client::fake();
    let mut form = adult_form();
    form.push(("role", "admin".to_owned()));

    app.post("/register").form(form).await.assert_redirect_to("/shelf");

    let user = User::query().first_or_fail().await?;
    assert_eq!(user.role, app::models::Role::User);
    Ok(())
}

#[laravel::test]
async fn sec_password_missing_from_breach_list_allowed(app: Application) {
    let others = "0018A45C4D1DEF81644B54AB7F969B88D65:3\r\n011053FD0102E94D6AE2F8B83D76FAF94F6:9\r\n";
    let _http = client::fake().with("api.pwnedpasswords.com/range/*", others);

    app.post("/register")
        .form(adult_form())
        .await
        .assert_redirect_to("/shelf");
}

/// One account can't be guessed at without end from many addresses.
#[laravel::test]
async fn sec_login_throttled_per_account_across_addresses(app: Application) -> laravel::Result<()> {
    user_with_password(EMAIL).await?;
    let log_in = async |address: u8, password: &'static str| {
        app.post("/login")
            .with_ip([203, 0, 113, address])
            .form([("email", EMAIL), ("password", password)])
            .await
    };

    for guess in 0..100 {
        log_in(guess / 4, "not the password")
            .await
            .assert_invalid_messages(&[("email", NO_MATCH)]);
    }
    log_in(200, PASSWORD)
        .await
        .assert_invalid_messages(&[("email", "Too many tries")])
        .assert_guest();
    Ok(())
}

/// A visitor who is already blocked doesn't use up the owner's tries.
#[laravel::test]
async fn sec_login_blocked_visitor_cannot_lock_the_owner_out(app: Application) -> laravel::Result<()> {
    user_with_password(EMAIL).await?;

    for _ in 0..29 {
        app.post("/login")
            .with_ip([203, 0, 113, 1])
            .form([("email", EMAIL), ("password", "not the password")])
            .await
            .assert_guest();
    }
    let key = format!("login-account:{EMAIL}");
    let quota = laravel::rate_limit::check(&key, laravel::rate_limit::Limit::per_hour(100)).await?;
    assert_eq!(quota.unwrap().remaining(), 95);
    Ok(())
}

#[laravel::test]
async fn sec_session_logout_invalidates_remember_cookie(app: Application) -> laravel::Result<()> {
    user_with_password(EMAIL).await?;
    let remembered = [("email", EMAIL), ("password", PASSWORD), ("remember", "true")];
    let login = app.post("/login").form(remembered).await;

    // Past the session's lifetime, only the remember cookie can keep them logged in.
    app.travel(5.hours());
    app.get("/shelf").with_cookies_from(&login).await.assert_ok();

    app.post("/logout")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/");
    app.get("/shelf")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/login");
    Ok(())
}

#[laravel::test]
async fn sec_session_remembered_for_30_days(app: Application) -> laravel::Result<()> {
    user_with_password(EMAIL).await?;
    let remembered = [("email", EMAIL), ("password", PASSWORD), ("remember", "true")];
    let login = app.post("/login").form(remembered).await;

    app.travel(29.days());
    app.get("/shelf").with_cookies_from(&login).await.assert_ok();
    app.travel(2.days());
    app.get("/shelf")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/login");
    Ok(())
}

/// The test client marks its requests as our own, so this one says it comes from another site.
#[laravel::test]
async fn sec_csrf_cross_site_posts_rejected(app: Application) -> laravel::Result<()> {
    let _http = client::fake();
    user_with_password("owner@example.test").await?;
    let owner = [("email", "owner@example.test"), ("password", PASSWORD)];
    let login = app.post("/login").form(owner).await;

    app.post("/register")
        .header("sec-fetch-site", "cross-site")
        .form(adult_form())
        .await
        .assert_status(403);
    app.post("/login")
        .header("sec-fetch-site", "cross-site")
        .form(owner)
        .await
        .assert_status(403)
        .assert_guest();
    app.post("/logout")
        .header("sec-fetch-site", "cross-site")
        .with_cookies_from(&login)
        .await
        .assert_status(403);

    assert_eq!(User::query().count().await?, 1);
    app.get("/shelf").with_cookies_from(&login).await.assert_ok();
    Ok(())
}

/// Back after logging out must not show the last user's page, from history or from the browser's cache.
#[laravel::test]
async fn sec_session_private_pages_are_not_kept(app: Application) -> laravel::Result<()> {
    let user = user_with_password(EMAIL).await?;

    let shelf = app.get("/shelf").acting_as(&user).await;
    assert_eq!(shelf.header("cache-control"), Some("no-store"));
    shelf.assert_see("\"encryptHistory\":true");

    // Also when the session has already ended.
    let logout = app.post("/logout").await;
    logout.assert_redirect_to("/");
    app.get("/")
        .with_cookies_from(&logout)
        .await
        .assert_see("\"clearHistory\":true");
    Ok(())
}

/// A session that expired or ended in another tab leads here, without a logout to clear the history.
#[laravel::test]
async fn sec_session_login_page_clears_history(app: Application) {
    app.get("/login").await.assert_see("\"clearHistory\":true");
}

#[laravel::test]
async fn story_0_1_regression_control_characters_in_name(app: Application) {
    let _http = client::fake();
    app.post("/register")
        .form(with(adult_form(), "name", "S\0m"))
        .await
        .assert_invalid(&["name"]);
}

#[laravel::test]
async fn story_0_1_regression_simultaneous_sign_ups(app: Application) -> laravel::Result<()> {
    let _http = client::fake();
    let sign_up = async || app.post("/register").form(adult_form()).await;
    let (a, b, c) = laravel::task::join!(sign_up(), sign_up(), sign_up());

    let mut created = 0;
    for response in [a, b, c] {
        if response.header("location").is_some_and(|url| url.ends_with("/shelf")) {
            created += 1;
        } else {
            response.assert_invalid_messages(&[("email", REGISTERED)]);
        }
    }
    assert_eq!(created, 1);
    assert_eq!(User::query().count().await?, 1);
    Ok(())
}

/// Only a taken email may say so. Anything else that goes wrong is our error.
#[laravel::test]
async fn story_0_1_regression_other_database_errors_are_not_a_taken_email(app: Application) -> laravel::Result<()> {
    let _http = client::fake();
    laravel::db::query!("ALTER TABLE users ADD CONSTRAINT nobody_fits CHECK (name = '')")
        .statement()
        .await?;

    app.post("/register").form(adult_form()).await.assert_status(500);
    Ok(())
}

/// A failed submit must not replace the form, or everything typed is lost.
#[laravel::test]
async fn story_0_1_regression_failed_submit_keeps_the_form(app: Application) {
    for _ in 0..20 {
        app.post("/register").await.assert_redirect();
    }

    let submit = app.post("/register").header("x-inertia", "true").await;
    submit.assert_status(429);
    assert_eq!(submit.header("x-inertia"), None);

    // Without JavaScript there is no form to keep, so the error page shows.
    app.post("/register")
        .await
        .assert_status(429)
        .assert_see("\"component\":\"Error\"");
}

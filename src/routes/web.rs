use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{
    account_deletion, admin, google_login, google_registration, google_relogin, profile, registration, session, shelf,
    welcome,
};
use crate::http::middleware::{never_cached, require_admin};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/", welcome::show);
        route.get("/register", registration::create);
        route
            .post("/register", registration::store)
            .middleware(Throttle::per_minute(20).bucket("register"));
        route.get("/login", session::create);
        // Per address, across accounts. The handler also limits each account.
        route
            .post("/login", session::store)
            .middleware(Throttle::per_minute(30).bucket("login"));

        route
            .middleware((never_cached, Throttle::per_minute(30).bucket("google")))
            .group(|route| {
                route.get("/auth/google/redirect", google_login::create);
                route.get("/auth/google/callback", google_login::store);
                route.get("/register/google", google_registration::create);
                route.post("/register/google", google_registration::store);
            });
    });

    route.middleware((Authenticate, never_cached)).group(|route| {
        route.get("/shelf", shelf::index);
        route.get("/profile", profile::show);
        route.put("/profile", profile::update);
        route.get("/profile/delete", account_deletion::create);
        route.post("/profile/delete", account_deletion::store);
        route.post("/profile/delete/google-login", google_relogin::store);
    });

    // Every admin page and action goes in this group.
    route
        .middleware((Authenticate, never_cached, require_admin))
        .group(|route| {
            route.get("/admin", admin::index);
        });

    route.post("/logout", session::destroy);

    route.fallback(async || laravel::abort(404));
}

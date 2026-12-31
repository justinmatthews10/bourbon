use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use laravel::rate_limit::Limit;

use crate::http::handlers::{
    account_deletion, admin, analytics, bottle_photos, bottle_status, bottles, catalog, exports, friend_blocks,
    friend_news, friend_preview, friend_removal, friend_requests, friend_search, friend_settings, friend_stash,
    friend_stats, friend_together, friends, google_login, google_registration, google_relogin, password_reset,
    phone_logins, photo_uploads, profile, public_pages, recommendations, registration, reset_link, session, shelf,
    shelf_entries, shelf_sort, suggestions, tastings, welcome,
};
use crate::http::middleware::{
    never_cached, no_referrer, no_reset_while_logged_in, only_the_person_shown, require_admin,
};
use crate::http::visitor::PerVisitor;

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/", welcome::show);
        route.get("/register", registration::create);
        route
            .post("/register", registration::store)
            .middleware(PerVisitor(Throttle::per_minute(20).bucket("register")));
        route.get("/login", session::create);
        // Per address, across accounts. The handler also limits each account.
        route
            .post("/login", session::store)
            .middleware(PerVisitor(Throttle::per_minute(30).bucket("login")));

        route
            .middleware((never_cached, PerVisitor(Throttle::per_minute(30).bucket("google"))))
            .group(|route| {
                route.get("/auth/google/redirect", google_login::create);
                route.get("/auth/google/callback", google_login::store);
                route.get("/register/google", google_registration::create);
                route.post("/register/google", google_registration::store);
            });
    });

    route.middleware(no_reset_while_logged_in).group(|route| {
        route.get("/forgot-password", reset_link::create);
        // Per address. The handler also limits each email.
        route
            .post("/forgot-password", reset_link::store)
            .middleware(PerVisitor(Throttle::per_minute(20).bucket("forgot-password")));
        // These addresses hold a secret, so nothing may keep or pass them on.
        route
            .middleware((
                never_cached,
                no_referrer,
                PerVisitor(Throttle::per_minute(30).bucket("reset-password")),
            ))
            .group(|route| {
                route.get("/reset-password/{token}", password_reset::create);
                route.post("/reset-password/{token}", password_reset::store);
            });
    });

    // For everyone. Not cached, because every page holds the name of whoever is logged in.
    route.middleware(never_cached).group(|route| {
        route.get("/privacy", public_pages::privacy);
        route.get("/terms", public_pages::terms);
    });

    route.get("/profile/export/{file}", exports::show).middleware((
        exports::guests_start_at_the_profile,
        Authenticate,
        never_cached,
        Throttle::per_minute(30).bucket("export"),
    ));

    route.middleware((Authenticate, never_cached)).group(|route| {
        route.get("/shelf", shelf::index);
        route.get("/catalog", catalog::index);
        route.get("/catalog/{product}", catalog::show);
        route.get("/catalog/{product}/shelf/create", shelf_entries::create);
        route.get("/bottles/{bottle}/edit", bottles::edit);
        route.get("/tastings/{tasting}/edit", tastings::edit);
        route.get("/suggestions/create", suggestions::create);
        route.get("/analytics", analytics::index);
        route.get("/recommendations", recommendations::index);
        route.get("/friends", friends::index);
        // Per person, so nobody can go through all usernames.
        route
            .middleware(Throttle::per_minute(60).bucket("find-friends"))
            .group(|route| {
                route.get("/friends/find", friend_search::index);
                route.get("/add/{username}", friend_requests::create);
            });
        route.get("/friends/news", friend_news::index);
        route.get("/friends/sharing", friend_settings::show);
        route.get("/friends/preview", friend_preview::show);
        // After every other address below /friends.
        route.get("/friends/{friend}", friend_stash::show);
        route.get("/friends/{friend}/stats", friend_stats::show);
        route.get("/friends/{friend}/together", friend_together::show);
        route.get("/profile", profile::show);
        route.put("/profile", profile::update);
        route.delete("/profile/phone-logins", phone_logins::destroy);
        route.get("/profile/delete", account_deletion::create);
        route.post("/profile/delete", account_deletion::store);
        route.post("/profile/delete/google-login", google_relogin::store);

        // Everything that changes someone's own shelf, bottles, tastings, suggestions or friends goes in this group.
        route.middleware(only_the_person_shown).group(|route| {
            // Per person. Typing in a whole collection in one evening never gets near it.
            route
                .middleware(Throttle::per_minute(60).and(Limit::per_day(1_000)).bucket("add"))
                .group(|route| {
                    route.post("/catalog/{product}/shelf", shelf_entries::store);
                    route.post("/catalog/{product}/tastings", tastings::store);
                });
            route.post("/suggestions", suggestions::store);
            route.put("/shelf/sort", shelf_sort::update);
            route.delete("/catalog/{product}/shelf", shelf_entries::destroy);
            route.put("/bottles/{bottle}", bottles::update);
            route.delete("/bottles/{bottle}", bottles::destroy);
            route.put("/bottles/{bottle}/status", bottle_status::update);
            route.delete("/bottles/{bottle}/status", bottle_status::destroy);
            route.post("/bottles/{bottle}/photo/uploads", photo_uploads::store);
            route.put("/bottles/{bottle}/photo", bottle_photos::update);
            route.delete("/bottles/{bottle}/photo", bottle_photos::destroy);
            route.put("/tastings/{tasting}", tastings::update);
            route.delete("/tastings/{tasting}", tastings::destroy);
            // Per person. A refused username says that it's taken.
            route
                .put("/friends/settings", friend_settings::update)
                .middleware(Throttle::per_minute(30).bucket("friend-settings"));
            // The handler also limits how many people someone asks in a day.
            route
                .post("/friends/requests", friend_requests::store)
                .middleware(Throttle::per_minute(30).bucket("friend-requests"));
            route.put("/friends/requests/{request}", friend_requests::update);
            route.delete("/friends/requests/{request}", friend_requests::destroy);
            route.post("/friends/blocks", friend_blocks::store);
            route.delete("/friends/blocks/{block}", friend_blocks::destroy);
            route.put("/friends/{friend}/sort", friend_stash::update);
            route.delete("/friends/{friend}", friend_removal::destroy);
        });
    });

    // Every admin page and action goes in this group.
    route
        .middleware((Authenticate, never_cached, require_admin))
        .group(|route| {
            route.get("/admin", admin::index);
            route.get("/admin/catalog", admin::catalog::index);
            route.get("/admin/catalog/{product}", admin::catalog::show);
            route.put("/admin/catalog/{product}", admin::catalog::update);
            route.post("/admin/catalog/{product}/rejection", admin::rejection::store);
            route.get("/admin/catalog/{product}/merge", admin::merge::create);
            route.get("/admin/catalog/{product}/merge/{kept}", admin::merge::show);
            route.post("/admin/catalog/{product}/merge/{kept}", admin::merge::store);
        });

    route.post("/logout", session::destroy);

    route.fallback(async || laravel::abort(404));
}

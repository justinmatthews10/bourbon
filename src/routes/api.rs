use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::api_tokens::ByToken;
use crate::http::handlers::api;
use crate::http::middleware::{never_cached, no_websites};
use crate::http::visitor::PerVisitor;

/// For a phone app: JSON, no cookies, and a token from `POST /api/login` with every request.
pub fn routes(route: &mut Router) {
    route.middleware(never_cached).group(|route| {
        // Per address, shared with the login page. The handler also limits each account.
        // A website is refused first, so it can't use up anyone's tries.
        route
            .post("/login", api::login::store)
            .middleware((no_websites, PerVisitor(Throttle::per_minute(30).bucket("login"))));

        route
            .middleware((
                PerVisitor(Throttle::per_minute(60).bucket("api")),
                Authenticate::via::<ByToken>(),
            ))
            .group(|route| {
                route.delete("/login", api::login::destroy);
                route.get("/me/export", api::export::show);
            });
    });
}

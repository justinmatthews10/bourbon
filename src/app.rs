use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::config::proxy::Proxy;
use crate::http::middleware::{HandleInertiaRequests, security_headers};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).health("/up");
        })
        .with_middleware(|middleware, config| {
            if config.section::<Proxy>().trust_hosting_proxy.unwrap_or(false) {
                middleware.trust_proxies(["*"]);
                // bin/deploy smoke-tests a new version at `candidate---<host>` before it gets traffic.
                let host = config.app.url.trim_start_matches("https://");
                middleware.trust_hosts([host.to_owned(), format!("candidate---{host}")]);
            }
            middleware.append(security_headers);
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}

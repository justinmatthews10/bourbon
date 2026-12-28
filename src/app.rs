use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::validation::PasswordRule;
use laravel::{inertia, model};

use crate::config::proxy::Proxy;
use crate::http::middleware::{HandleInertiaRequests, keep_form_on_failure, security_headers};
use crate::models::User;
use crate::{photos, routes};

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_services(|app| {
            // Length only: composition rules push people to predictable passwords (NIST SP 800-63B).
            app.instance(PasswordRule::min(12).max(64));
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>().remember_for(30.days());
        })
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).api(routes::api::routes).health("/up");
        })
        .with_ticks(|ticks, _| {
            ticks
                .every(5.minutes(), photos::clean_up)
                .name("clean-up-photos")
                .when(|host| host.is_server())
                .immediately();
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
                web.append(keep_form_on_failure);
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}

use laravel::cookie::EncryptCookies;
use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::validation::PasswordRule;
use laravel::{inertia, model};

use crate::config::proxy::Proxy;
use crate::http::middleware::{HandleInertiaRequests, THEME, chosen_theme, keep_form_on_failure, security_headers};
use crate::http::time_zone::TIME_ZONE;
use crate::http::visitor::use_our_address;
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
                // Not more often: each run wakes the hosted database, which has a monthly limit of hours awake.
                .every(1.hours(), photos::clean_up)
                .name("clean-up-photos")
                .when(|host| host.is_server())
                .immediately();
        })
        .with_middleware(|middleware, config| {
            let proxy = config.section::<Proxy>();
            if proxy.trust_hosting_proxy.unwrap_or(false) {
                middleware.trust_proxies(["*"]);
                let site = config.app.url.trim_start_matches("https://").to_owned();
                let hosted = proxy.hosting_host.clone().unwrap_or_else(|| site.clone());
                // bin/deploy smoke-tests a new version at `candidate---<host>` before it gets traffic.
                middleware.trust_hosts([format!("candidate---{hosted}"), hosted, site]);
            }
            middleware.append(security_headers);
            middleware.append(chosen_theme);
            middleware.replace(EncryptCookies::except([TIME_ZONE, THEME]));
            middleware.web(|web| {
                web.prepend(use_our_address);
                web.append(keep_form_on_failure);
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}

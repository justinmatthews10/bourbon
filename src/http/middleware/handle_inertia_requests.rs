use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use laravel::time::tz::TimeZone;
use serde_json::json;

use crate::friends::{feed, requests};
use crate::http::time_zone;
use crate::models::{AdminPolicy, User};
use crate::photos;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let person = user.clone();
        let zone = time_zone::of(request);

        Ok(props! {
            app_name => laravel::config().app.name.clone(),
            auth => json!({
                "user": user.map(|user| json!({ "id": user.id, "name": user.name, "email": user.email })),
                // Only for showing the link. The admin routes check for themselves.
                "admin": request.can(AdminPolicy::access, ()).await?,
            }),
            // The dot beside Friends. After the page's own work, because opening Friends takes it away.
            friends_news => inertia::lazy(async move || friends_news(person, &zone).await),
            // Tells which saved pages are from before a change (resources/js/lib/refresh-on-back.ts).
            made_at => laravel::now().timestamp().as_millisecond(),
            // Without storage settings there's nowhere to keep them, so pages leave them out.
            photos => photos::enabled().then(|| json!({ "most_bytes": photos::MOST_BYTES })),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    /// With `clear_history` at logout and on the login page, the back button can't bring back a logged-out user's pages.
    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}

async fn friends_news(person: Option<User>, zone: &TimeZone) -> laravel::Result<bool> {
    let Some(person) = person else { return Ok(false) };
    Ok(requests::any_waiting(&person).await? || feed::any_new(&person, zone).await?)
}

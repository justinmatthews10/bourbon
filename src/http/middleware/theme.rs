use laravel::cookie::Cookie;
use laravel::http::{Next, middleware};
use laravel::prelude::*;
use laravel::view;

/// Set by `lib/theme.ts` in the browser, so it isn't encrypted and can hold anything.
pub const THEME: &str = "theme";

/// Opens every page in the colors chosen on this device, without showing the other ones first.
#[middleware]
pub async fn chosen_theme(request: Request, next: Next) -> Response {
    let chosen = request
        .cookie(THEME)
        .filter(|theme| theme == "light" || theme == "dark");
    view::share("theme", chosen.clone().unwrap_or_default());
    // Not for a visit from an open page: its answer could arrive after another choice, and undo it.
    let opens_page = !request.headers().contains_key("x-inertia");

    let response = next.run(request).await;
    match chosen {
        // Safari keeps a cookie set by a script for 7 days, and one set by the server for as long as it says.
        Some(theme) if opens_page => response.with_cookie(Cookie::new(THEME, theme).forever().http_only(false)),
        _ => response,
    }
}

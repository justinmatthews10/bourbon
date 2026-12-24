use laravel::http::{Next, middleware};
use laravel::prelude::*;
use laravel::view;

/// Tells browsers to run only our own scripts and load styles and fonts only from us and our font host.
/// Off in local development, where Vite serves scripts from another port.
#[middleware]
pub async fn security_headers(request: Request, next: Next) -> Response {
    if laravel::config().app.env.is_local() {
        return next.run(request).await;
    }

    let nonce = laravel::str::random(32);
    view::use_csp_nonce(&nonce);

    let policy = [
        "default-src 'self'",
        &format!("script-src 'nonce-{nonce}' 'strict-dynamic'"),
        &format!("style-src 'self' 'nonce-{nonce}' https://fonts.bunny.net"),
        "font-src 'self' https://fonts.bunny.net",
        "img-src 'self' data: blob:",
        "object-src 'none'",
        "base-uri 'self'",
        "form-action 'self'",
        "frame-ancestors 'self'",
    ]
    .join("; ");

    next.run(request)
        .await
        .with_header("content-security-policy", policy)
        .with_header("referrer-policy", "strict-origin-when-cross-origin")
}

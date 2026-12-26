use laravel::http::{Next, middleware};
use laravel::prelude::*;
use laravel::view;

/// Tells browsers to run only our own scripts and load styles and fonts only from us.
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
        &format!("style-src 'self' 'nonce-{nonce}'"),
        "font-src 'self'",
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

/// For logged-in pages: after logging out, Back must not find a copy in the browser's cache.
#[middleware]
pub async fn never_cached(request: Request, next: Next) -> Response {
    next.run(request).await.with_header("cache-control", "no-store")
}

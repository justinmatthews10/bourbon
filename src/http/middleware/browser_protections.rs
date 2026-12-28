use laravel::http::{Next, middleware};
use laravel::prelude::*;
use laravel::view;

use crate::photos;

/// Tells browsers to run only our own scripts and load styles and fonts only from us.
/// Off in local development, where Vite serves scripts from another port.
#[middleware]
pub async fn security_headers(request: Request, next: Next) -> Response {
    if laravel::config().app.env.is_local() {
        return next.run(request).await;
    }

    let nonce = laravel::str::random(32);
    view::use_csp_nonce(&nonce);

    // Photos go straight from the browser to storage and back.
    let photo_storage = photos::allowed_source().unwrap_or_default();

    let policy = [
        "default-src 'self'",
        &format!("script-src 'nonce-{nonce}' 'strict-dynamic'"),
        &format!("style-src 'self' 'nonce-{nonce}'"),
        "font-src 'self'",
        &format!("img-src 'self' data: blob: {photo_storage}"),
        &format!("connect-src 'self' {photo_storage}"),
        "object-src 'none'",
        "base-uri 'self'",
        "form-action 'self'",
        "frame-ancestors 'self'",
    ]
    .join("; ");

    let response = next.run(request).await.with_header("content-security-policy", policy);
    if response.headers().contains_key("referrer-policy") {
        return response;
    }
    response.with_header("referrer-policy", "strict-origin-when-cross-origin")
}

/// For pages whose address holds a secret: the browser never tells another page or site where it came from.
#[middleware]
pub async fn no_referrer(request: Request, next: Next) -> Response {
    next.run(request).await.with_header("referrer-policy", "no-referrer")
}

/// For logged-in pages: after logging out, Back must not find a copy in the browser's cache.
#[middleware]
pub async fn never_cached(request: Request, next: Next) -> Response {
    next.run(request).await.with_header("cache-control", "no-store")
}

/// For the phone app's login: a website could otherwise have its visitors' browsers guess passwords. Every browser
/// names the website with an `Origin`, and a phone app has none.
#[middleware]
pub async fn no_websites(request: Request, next: Next) -> Response {
    if request.headers().contains_key("origin") {
        return StatusCode::FORBIDDEN.into_response();
    }
    next.run(request).await
}

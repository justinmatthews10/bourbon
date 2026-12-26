use laravel::http::{Next, middleware};
use laravel::prelude::*;

/// When a form submit fails with a 429 or 5xx, answers without a page, so the browser keeps the
/// form as typed and `RequestProblem` explains what happened.
#[middleware]
pub async fn keep_form_on_failure(request: Request, next: Next) -> Response {
    let submitted = request.header("x-inertia").is_some() && request.method() != "GET";
    let response = next.run(request).await;

    let status = response.status();
    if submitted && (status == 429 || status.is_server_error()) && response.headers().contains_key("x-inertia") {
        return status.into_response();
    }
    response
}

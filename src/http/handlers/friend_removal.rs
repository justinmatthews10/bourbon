use laravel::prelude::*;

pub async fn destroy() -> laravel::Result<Redirect> {
    Err(laravel::abort(404))
}

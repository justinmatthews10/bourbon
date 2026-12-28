use laravel::prelude::*;

pub async fn store() -> laravel::Result<Redirect> {
    Err(laravel::abort(404))
}

pub async fn destroy() -> laravel::Result<Redirect> {
    Err(laravel::abort(404))
}

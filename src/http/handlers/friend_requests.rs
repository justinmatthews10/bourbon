use laravel::inertia::Page;
use laravel::prelude::*;

pub async fn create() -> laravel::Result<Page> {
    Err(laravel::abort(404))
}

pub async fn store() -> laravel::Result<Redirect> {
    Err(laravel::abort(404))
}

pub async fn update() -> laravel::Result<Redirect> {
    Err(laravel::abort(404))
}

pub async fn destroy() -> laravel::Result<Redirect> {
    Err(laravel::abort(404))
}

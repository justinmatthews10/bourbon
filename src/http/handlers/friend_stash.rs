use laravel::inertia::Page;
use laravel::prelude::*;

pub async fn show() -> laravel::Result<Page> {
    Err(laravel::abort(404))
}

pub async fn update() -> laravel::Result<Redirect> {
    Err(laravel::abort(404))
}

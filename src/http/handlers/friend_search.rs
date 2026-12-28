use laravel::inertia::Page;

pub async fn index() -> laravel::Result<Page> {
    Err(laravel::abort(404))
}

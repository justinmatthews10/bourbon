use laravel::prelude::*;

use crate::export::{self, Export};
use crate::models::User;

/// Everything the person keeps in the app, in the shape that `docs/product/export-format.md` describes.
pub async fn show(user: Authenticated<User>) -> laravel::Result<Json<Export>> {
    export::of(&user).await.map(Json)
}

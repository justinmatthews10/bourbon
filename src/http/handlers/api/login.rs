use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use serde_json::{Value, json};

use crate::api_tokens;
use crate::http::handlers::session;
use crate::http::visitor;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(
        bail,
        required.message("Enter your email."),
        email.message("Enter a full email address, like sam@example.com.")
    )]
    email: String,
    #[validate(required.message("Enter your password."))]
    password: Password,
}

/// The same limits and the same answers as the login page.
pub async fn store(auth: Auth<User>, form: ValidRequest<Login>) -> laravel::Result<Json<Value>> {
    let network = visitor::network(form.request());
    let user = session::prove(&auth, &form.email, &form.password, &network).await?;
    let Some(new) = api_tokens::issue(&user).await? else {
        invalid!(email => session::NO_MATCH);
    };

    Ok(Json(json!({ "token": new.token, "expires_at": new.expires_at })))
}

pub async fn destroy(request: Request) -> laravel::Result<StatusCode> {
    if let Some(token) = request.bearer_token() {
        api_tokens::end(token).await?;
    }
    Ok(StatusCode::NO_CONTENT)
}

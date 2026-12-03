use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};

use crate::auth::{
    ACCESS_TOKEN_PREFIX,
    error::{AuthError, Result},
};
use crate::{auth::token::TokenService, startup::AppState};

#[derive(Debug, Clone)]
pub(crate) struct AuthenticatedUser {
    pub user_id: uuid::Uuid,
}

pub(crate) async fn require_auth(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Result<Response> {
    let token = request
        .headers()
        .get("Cookie")
        .and_then(|value| value.to_str().ok())
        .and_then(|cookies| {
            cookies.split(';').find_map(|cookie| {
                let cookie = cookie.trim();
                if cookie.starts_with(ACCESS_TOKEN_PREFIX) {
                    Some(cookie.trim_start_matches(ACCESS_TOKEN_PREFIX).to_string())
                } else {
                    None
                }
            })
        })
        .ok_or(AuthError::UnAuthorized)?;

    // let token = request
    //     .headers()
    //     .get("Authorization")
    //     .and_then(|value| value.to_str().ok())
    //     .and_then(|value| value.strip_prefix("Bearer "))
    //     .ok_or(AuthError::UnAuthorized)?;

    let claims = state.token_service.verify(&token)?;
    request.extensions_mut().insert(AuthenticatedUser {
        user_id: claims.sub,
    });
    Ok(next.run(request).await)
}

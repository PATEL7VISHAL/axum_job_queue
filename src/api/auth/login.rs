use axum::{
    Json, Router,
    extract::State,
    response::IntoResponse,
    routing::{Route, post},
};
use tracing::instrument;

use crate::api::error::{Error, Result};
use crate::startup::AppState;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct LoginUserRequest {
    pub email: String,
    pub password: String,
}
#[derive(Debug, Serialize)]
pub struct LoginUserResponse {
    pub token_type: String,
    pub expires_in: u64,
}

#[instrument(name = "POST: login_user", skip_all)]
pub async fn login_user(
    State(state): State<AppState>,
    Json(request): Json<LoginUserRequest>,
) -> Result<impl IntoResponse> {
    let (headers, response) =
        crate::auth::service::login(&state, &request.email, &request.password).await?;
    return Ok((headers, Json(response)));
}

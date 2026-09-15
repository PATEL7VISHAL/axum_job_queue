use axum::{
    extract::{Json, State},
    response::IntoResponse,
};
use serde::{Deserialize, Serialize};
use sqlx::types::chrono::{DateTime, Utc};
use tracing::instrument;

use crate::services;
use crate::startup::AppState;
use crate::{
    api::error::{Error, Result},
    models::users::User,
};

#[derive(Deserialize)]
pub(crate) struct CreateUserRequest {
    pub name: String,
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub(crate) struct CreateUserResponse {
    user_id: uuid::Uuid,
    created_at: String,
}

impl From<User> for CreateUserResponse {
    fn from(value: User) -> Self {
        Self {
            user_id: value.id,
            created_at: value.created_at.to_string(),
        }
    }
}

#[instrument(name = "POST: Create User", skip_all)]
pub async fn create_user(
    State(state): State<AppState>,
    Json(request): Json<CreateUserRequest>,
) -> Result<Json<CreateUserResponse>> {
    let user = crate::services::users::create_user(&state, request).await?;
    Ok(Json(user.into()))
}

use crate::{
    api::{
        error::{Error, Result},
        jobs::JobResponse,
    },
    auth::middleware::AuthenticatedUser,
    startup::AppState,
};
use axum::{
    extract::{Extension, Json, State},
    response::IntoResponse,
};
use serde::{Deserialize, Serialize};
use tracing::instrument;

#[derive(Debug, Serialize, Deserialize)]
pub struct JobPayload {
    pub to: String,
    pub message: String,
    pub retries: i32,
}

#[derive(Deserialize)]
pub struct CreateJobRequest {
    pub job_type: String,
    pub payload: JobPayload,
}

#[derive(Serialize)]
pub struct CreateJobResponse {
    pub job_id: uuid::Uuid,
    pub created_at: String,
    pub status: String,
    pub attempts: i32,
}
impl Into<CreateJobResponse> for crate::models::jobs::Job {
    fn into(self) -> CreateJobResponse {
        CreateJobResponse {
            job_id: self.id,
            created_at: self.created_at.to_string(),
            status: self.status,
            attempts: self.attempts,
        }
    }
}

// require_auth vai middleware
#[instrument(name = "POST: Create Job", skip_all)]
pub async fn create_job(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthenticatedUser>,
    Json(request): Json<CreateJobRequest>,
) -> Result<Json<CreateJobResponse>> {
    let job = crate::services::jobs::create_job(&state, auth_user.user_id, request)
        .await?
        .into();
    Ok(Json(job))
}

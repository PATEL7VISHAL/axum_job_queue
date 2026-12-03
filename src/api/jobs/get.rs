use crate::{
    api::{error::Result, jobs::JobResponse},
    auth::middleware::AuthenticatedUser,
    services::jobs::{create_job, find_job_by_id, list_jobs_by_user},
    startup::AppState,
};
use axum::Json;
use axum::extract::{Extension, Path, State};
use serde::{Deserialize, Serialize};
use tracing::instrument;
use uuid::Uuid;

#[instrument(name = "GET: Get Job by Id", skip_all)]
pub async fn get_job_by_id(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthenticatedUser>,
    Path(job_id): Path<Uuid>,
) -> Result<Json<JobResponse>> {
    let job = find_job_by_id(&state, job_id).await?;
    Ok(Json(job.into()))
}

#[instrument(name = "GET: Get Jobs by User", skip_all)]
pub async fn get_jobs(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthenticatedUser>,
) -> Result<Json<Vec<JobResponse>>> {
    let user_id: Uuid = todo!(); // Replace with actual user ID retrieval logic
    let jobs = list_jobs_by_user(&state, user_id).await?;
    let jobs = Json(jobs.into_iter().map(|e| e.into()).collect::<Vec<_>>());
    Ok(jobs)
}

use axum::response::IntoResponse;
use uuid::Uuid;

use crate::api::jobs::create::CreateJobRequest;
use crate::models::jobs::Job;
use crate::services::error::Result;
use crate::startup::AppState;

#[derive(Debug)]
pub enum JobsValidationError {
    InvalidJobType,
    InvalidPayload,
    InvalidJobId,
}
impl std::fmt::Display for JobsValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            JobsValidationError::InvalidJobType => write!(f, "Invalid job type"),
            JobsValidationError::InvalidPayload => write!(f, "Invalid payload"),
            JobsValidationError::InvalidJobId => write!(f, "Invalid job id"),
        }
    }
}
impl IntoResponse for JobsValidationError {
    fn into_response(self) -> axum::response::Response {
        (axum::http::StatusCode::BAD_REQUEST, self.to_string()).into_response()
    }
}

pub struct CreateJob {
    pub user_id: Uuid,
    pub job_type: String,
    pub payload: serde_json::Value,
    pub status: String,
}

impl TryFrom<(Uuid, CreateJobRequest)> for CreateJob {
    type Error = JobsValidationError;

    fn try_from(
        (user_id, value): (Uuid, CreateJobRequest),
    ) -> core::result::Result<Self, Self::Error> {
        if value.job_type.is_empty() {
            return Err(JobsValidationError::InvalidJobType);
        }

        if value.payload.to.is_empty()
            || value.payload.message.is_empty()
            || value.payload.retries < 0
        {
            return Err(JobsValidationError::InvalidPayload);
        }
        let payload = serde_json::to_value(&value.payload)
            .map_err(|_| JobsValidationError::InvalidPayload)?;

        Ok(Self {
            user_id,
            job_type: value.job_type,
            payload,
            status: "pending".to_string(),
        })
    }
}

pub async fn create_job(state: &AppState, user_id: Uuid, request: CreateJobRequest) -> Result<Job> {
    let new_job = CreateJob::try_from((user_id, request))?;
    let job = state.get_store().create_job(new_job).await?;
    Ok(job)
}

pub async fn find_job_by_id(state: &AppState, job_id_str: String) -> Result<Job> {
    let job_id = Uuid::parse_str(&job_id_str).map_err(|e| JobsValidationError::InvalidJobId)?;
    let job = state.get_store().find_job_by_id(job_id).await?;
    Ok(job)
}

pub async fn list_jobs_by_user(state: &AppState, user_id: Uuid) -> Result<Vec<Job>> {
    let jobs = state.get_store().list_jobs_by_user(user_id).await?;
    Ok(jobs)
}

pub async fn update_job_status(state: &AppState, job_id: Uuid, new_status: String) -> Result<Job> {
    let job = state
        .get_store()
        .update_job_status(job_id, new_status)
        .await?;
    Ok(job)
}

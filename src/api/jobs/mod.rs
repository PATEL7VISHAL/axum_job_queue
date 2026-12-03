pub(crate) mod create;
pub(crate) mod get;

use axum::{
    Router, middleware,
    routing::{Route, get, post},
};
pub use create::create_job;
pub use get::{get_job_by_id, get_jobs};
use serde::Serialize;

use crate::startup::AppState;

#[derive(Debug, Clone, Serialize)]
pub struct JobResponse {
    pub job_id: uuid::Uuid,
    pub created_at: String,
    pub status: String,
    pub attempts: i32,
}
impl Into<JobResponse> for crate::models::jobs::Job {
    fn into(self) -> JobResponse {
        JobResponse {
            job_id: self.id,
            created_at: self.created_at.to_string(),
            status: self.status,
            attempts: self.attempts,
        }
    }
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", post(create_job))
        .route("/", get(get_jobs))
        .route("/{id}", get(get_job_by_id))
}

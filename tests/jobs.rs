#![allow(unused)]

pub mod common;
pub use common::{Result, fake_utils, test_app};

pub use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug, Serialize, Deserialize)]
pub struct JobPayload {
    to: String,
    message: String,
    retries: i32,
}

#[derive(Debug, Deserialize)]
pub struct CreateJobResponse {
    pub job_id: uuid::Uuid,
    pub created_at: String,
    pub status: String,
    pub attempts: i32,
}

#[derive(Debug, Serialize)]
pub struct CreateJobRequest {
    pub job_type: String,
    pub payload: JobPayload,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobResponse {
    pub job_id: uuid::Uuid,
    pub created_at: String,
    pub status: String,
    pub attempts: i32,
}

pub fn get_default_create_job_input() -> CreateJobRequest {
    CreateJobRequest {
        job_type: "test_job".to_string(),
        payload: JobPayload {
            to: fake_utils::get_dummy_email(),
            message: "Hello, this is a test job.".to_string(),
            retries: 3,
        },
    }
}

mod jobs {
    use super::*;
    mod create;
    mod get;
}

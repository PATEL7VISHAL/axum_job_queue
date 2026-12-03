#![allow(unused)]

pub mod common;
pub use common::{Result, fake_utils, test_app};

pub use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug, Serialize)]
pub struct CreateJobResponse {
    pub job_id: uuid::Uuid,
    pub created_at: String,
    pub status: String,
    pub attempts: i32,
}

#[derive(Deserialize)]
pub struct CreateJobRequest {
    pub job_type: String,
    pub payload: String,
}

mod jobs {
    use super::*;
    mod create;
    mod get;
}

#![allow(unused)]

pub mod common;
pub use common::{Result, fake_utils, test_app};
pub use job_queue::auth::ACCESS_TOKEN_COOKIE;
pub use reqwest::Client;
use serde::{Deserialize, Serialize};
pub use serde_json::json;

#[derive(Debug, Deserialize)]
pub(crate) struct CreateUserResponse {
    pub user_id: uuid::Uuid,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginUserResponse {
    pub token_type: String,
    pub expires_in: u64,
}

mod users {
    use super::*;
    mod create;
    mod login;
    mod logout;
}

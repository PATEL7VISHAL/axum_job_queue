#![allow(unused)]

pub mod common;
pub use common::Result;
pub use job_queue::auth::ACCESS_TOKEN_COOKIE;
pub use reqwest::Client;
pub use serde_json::json;

mod user {
    use super::*;
    mod create;
    mod login;
    mod logout;
}

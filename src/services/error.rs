use axum::response::IntoResponse;
use derive_more::From;

use crate::{services::users::UsersValidationError, store::error::StoreError};
use axum::http::StatusCode;

pub type Result<T> = core::result::Result<T, Error>;
#[derive(Debug, From)]
pub enum Error {
    #[from]
    Users(UsersValidationError),
    // #[From]
    // Jobs(JobsValidationError),
    #[from]
    Store(StoreError),
}

impl IntoResponse for Error {
    fn into_response(self) -> axum::response::Response {
        match self {
            Self::Users(e) => (StatusCode::BAD_REQUEST, format!("MSG: {:?}", e)).into_response(),
            _ => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        }
    }
}

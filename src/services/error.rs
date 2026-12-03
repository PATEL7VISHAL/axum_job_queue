use axum::response::IntoResponse;
use derive_more::From;

use crate::{
    services::{jobs::JobsValidationError, users::UsersValidationError},
    store::error::StoreError,
};
use axum::http::StatusCode;

pub type Result<T> = core::result::Result<T, Error>;
#[derive(Debug, From)]
pub enum Error {
    #[from]
    Users(UsersValidationError),

    #[from]
    Jobs(JobsValidationError),

    #[from]
    Store(StoreError),

    #[from]
    Crypt(crate::crypt::error::Error),
}

impl IntoResponse for Error {
    fn into_response(self) -> axum::response::Response {
        match self {
            Self::Users(e) => e.into_response(),
            _ => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        }
    }
}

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
            Self::Jobs(e) => e.into_response(),
            Self::Store(e) => match e {
                StoreError::EntryNotFound { entry, id } => {
                    (StatusCode::NOT_FOUND, format!("{entry} not found")).into_response()
                }
                _ => {
                    tracing::error!("Store error: {:?}", e);
                    (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error").into_response()
                }
            },
            _ => {
                tracing::error!("Internal server error: {:?}", self);
                StatusCode::INTERNAL_SERVER_ERROR.into_response()
            }
        }
    }
}

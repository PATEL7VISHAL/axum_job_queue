use axum::response::IntoResponse;
use derive_more::From;

use axum::http::StatusCode;

pub type Result<T> = core::result::Result<T, Error>;

#[derive(Debug, From)]
pub enum Error {
    #[from]
    Service(crate::services::error::Error),

    Unexpected(String),

    #[from]
    Auth(crate::auth::error::AuthError),
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}
impl std::error::Error for Error {}

impl IntoResponse for Error {
    fn into_response(self) -> axum::response::Response {
        match self {
            Self::Service(e) => e.into_response(),
            Self::Unexpected(msg) => (StatusCode::BAD_REQUEST, msg).into_response(),
            Self::Auth(e) => e.into_response(),
            _ => {
                tracing::error!("Unexpected error: {:?}", self);
                StatusCode::INTERNAL_SERVER_ERROR.into_response()
            }
        }
    }
}

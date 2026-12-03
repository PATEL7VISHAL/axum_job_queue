use axum::http::StatusCode;
use axum::response::IntoResponse;
use derive_more::From;
use serde_json::json;

pub(crate) type Result<T> = core::result::Result<T, AuthError>;

#[derive(Debug, From)]
pub enum AuthError {
    InvalidCredentials,
    TokenGenerationFailed,
    CookieGenerationFailed,
    DatabaseError(String),
    UnAuthorized,

    UnAuthorizedStr(&'static str),

    #[from]
    Crypt(crate::crypt::error::Error),

    #[from]
    Store(crate::store::error::StoreError),

    #[from]
    UserValidation(crate::services::users::UsersValidationError),
}

impl core::fmt::Display for AuthError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}
impl std::error::Error for AuthError {}

impl IntoResponse for AuthError {
    fn into_response(self) -> axum::response::Response {
        let status_code = match self {
            AuthError::InvalidCredentials => {
                return (
                    StatusCode::UNAUTHORIZED,
                    axum::Json(json!({ "error": "Invalid email or password" })),
                )
                    .into_response();
            }
            AuthError::TokenGenerationFailed => StatusCode::INTERNAL_SERVER_ERROR,
            AuthError::DatabaseError(_) => StatusCode::INTERNAL_SERVER_ERROR,
            AuthError::UnAuthorized => {
                return (
                    StatusCode::UNAUTHORIZED,
                    axum::Json(json!({ "error": "Unauthorized access" })),
                )
                    .into_response();
            }
            AuthError::UserValidation(e) => return e.into_response(),
            _ => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        };
        let body = serde_json::json!({
            "error": self.to_string(),
        });
        (status_code, axum::Json(body)).into_response()
    }
}

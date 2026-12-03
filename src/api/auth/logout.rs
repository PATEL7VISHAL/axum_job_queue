use crate::{api::error::Result, auth::middleware::AuthenticatedUser, startup::AppState};
use axum::{
    extract::{Extension, Request, State},
    middleware::Next,
    response::{IntoResponse, Response},
};
use tracing::instrument;

#[instrument(name = "GET logout_user", skip_all)]
pub async fn logout(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthenticatedUser>,
) -> Result<Response> {
    let headers = crate::auth::service::logout(&state).await?;
    Ok(headers.into_response())
}

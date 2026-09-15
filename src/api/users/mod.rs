pub(crate) mod create;

use axum::{
    routing::{post, Route},
    Router,
};
pub use create::create_user;

use crate::startup::AppState;

pub fn routes(state: AppState) -> Router {
    Router::new()
        .route("/create_user", post(create_user))
        .with_state(state)
}

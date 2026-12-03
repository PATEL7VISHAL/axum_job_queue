pub(crate) mod create;

use axum::{
    Router,
    routing::{Route, post},
};
pub use create::create_user;

use crate::startup::AppState;

pub fn routes() -> Router<AppState> {
    Router::new().route("/create", post(create_user))
}

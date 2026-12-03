use axum::{
    Router,
    extract::State,
    routing::{Route, get, post},
};

use crate::startup::AppState;

pub mod login;
pub mod logout;

pub fn routes(app_state: AppState) -> Router<AppState> {
    Router::new()
        .route("/login", post(login::login_user))
        .route(
            "/logout",
            get(logout::logout).route_layer(axum::middleware::from_fn_with_state(
                app_state.clone(),
                crate::auth::middleware::require_auth,
            )),
        )
}

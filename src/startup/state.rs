use std::sync::Arc;

use sqlx::{PgConnection, PgPool, postgres::PgPoolOptions};

use crate::{config::DatabaseSettings, error::Result, store::Store};

pub type SharedAppState = Arc<AppState>;

#[derive(Clone)]
pub struct AppState {
    pg_pool: PgPool,
    hmac_secret: Arc<str>,
    pub token_service: crate::auth::token::TokenService,
}

fn get_db_connection_pool(db_config: DatabaseSettings) -> PgPool {
    PgPoolOptions::new().connect_lazy_with(db_config.get_connection_options())
}

pub fn get_app_state(config: crate::config::Settings) -> Result<AppState> {
    let pg_pool = get_db_connection_pool(config.database);
    Ok(AppState {
        pg_pool,
        hmac_secret: Arc::from(config.application.hmac_secret),
        token_service: crate::auth::token::TokenService::new(
            config.application.jwt_secret,
            config.application.jwt_expiration_seconds,
        ),
    })
}

impl<'a> AppState {
    pub fn get_store(&'a self) -> Store<'a> {
        Store::new(&self.pg_pool)
    }

    pub fn get_hmac_secret(&self) -> &str {
        &self.hmac_secret
    }
}

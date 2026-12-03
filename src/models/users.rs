use sqlx::types::{
    chrono::{DateTime, Utc},
    time::OffsetDateTime,
};
use uuid::Uuid;

use crate::models::DbBmc;

pub struct User {
    pub id: Uuid,
    pub email: String,
    pub created_at: OffsetDateTime,
    pub password_hash: String,
}

impl DbBmc for User {
    const TABLE: &'static str = "users";
}

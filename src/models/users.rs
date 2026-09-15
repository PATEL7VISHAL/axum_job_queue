use sqlx::types::chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::models::DbBmc;

pub struct User {
    pub id: Uuid,
    pub email: String,
    pub created_at: DateTime<Utc>,
}

impl DbBmc for User {
    const TABLE: &'static str = "users";
}

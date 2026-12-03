use sqlb::HasFields;
use sqlx::types::{
    chrono::{DateTime, Utc},
    time::OffsetDateTime,
};

use crate::models::DbBmc;

#[derive(Debug, Clone, sqlx::FromRow, sqlb::Fields)]
pub struct Job {
    pub id: uuid::Uuid,
    pub user_id: uuid::Uuid,
    pub job_type: String,
    pub status: String,
    pub attempts: i32,
    pub max_attempts: i32,
    pub last_error: String,
    pub sheduled_at: OffsetDateTime,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

impl DbBmc for Job {
    const TABLE: &'static str = "jobs";
}

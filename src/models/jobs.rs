use sqlx::types::chrono::{DateTime, Utc};

use crate::models::DbBmc;

pub struct Job {
    pub id: uuid::Uuid,
    pub user_id: uuid::Uuid,
    pub job_type: String,
    pub status: String,
    pub attempts: u16,
    pub max_attempts: u16,
    pub last_error: String,
    pub sheduled_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl DbBmc for Job {
    const TABLE: &'static str = "jobs";
}

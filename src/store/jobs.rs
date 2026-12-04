use sqlb::HasFields;
use uuid::Uuid;

use crate::{
    models::{DbBmc, jobs::Job, users::User},
    services::{jobs::CreateJob, users::NewUser},
    store::{Store, error::StoreError},
};
use serde::{Deserialize, Serialize};
use sqlx::{
    FromRow,
    types::{chrono::DateTime, time::OffsetDateTime},
};

use super::error::Result;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(transparent)]
pub struct JsonbValue(pub serde_json::Value);

sqlb::bindable!(JsonbValue);

impl<'a> Store<'a> {
    pub async fn create_job(&'a self, input: CreateJob) -> Result<Job> {
        let id = Uuid::now_v7();
        let (created_at,) = sqlb::insert()
            .table(Job::TABLE)
            .data(vec![
                ("id", id).into(),
                ("user_id", input.user_id).into(),
                ("job_type", input.job_type.as_str()).into(),
                ("payload", JsonbValue(input.payload)).into(),
                ("status", input.status.as_str()).into(),
                ("last_error", "").into(),
            ])
            .returning(&["created_at"])
            .fetch_one::<_, (OffsetDateTime,)>(self.pool)
            .await?;

        Ok(Job {
            id,
            user_id: input.user_id,
            status: input.status,
            job_type: input.job_type,
            attempts: 0,
            max_attempts: 0,
            last_error: "".to_string(),
            sheduled_at: created_at,
            updated_at: created_at,
            created_at,
        })
    }

    pub async fn find_job_by_id(&'a self, id: Uuid) -> Result<Job> {
        let job_res = sqlb::select()
            .table(Job::TABLE)
            .columns(Job::field_names())
            .and_where_eq("id", id)
            .fetch_optional::<_, Job>(self.pool)
            .await?;

        if let Some(job) = job_res {
            Ok(job)
        } else {
            Err(StoreError::EntryNotFound {
                entry: Job::TABLE,
                id: id.to_string(),
            })
        }
    }

    pub async fn list_jobs_by_user(&'a self, user_id: Uuid) -> Result<Vec<Job>> {
        let jobs = sqlb::select()
            .table(Job::TABLE)
            .columns(Job::field_names())
            .and_where_eq("user_id", user_id)
            .fetch_all::<_, Job>(self.pool)
            .await?;

        Ok(jobs)
    }

    pub async fn update_job_status(&'a self, id: Uuid, status: String) -> Result<Job> {
        let job = sqlb::update()
            .table(Job::TABLE)
            .data(vec![
                ("status", status.as_str()).into(),
                ("updated_at", OffsetDateTime::now_utc()).into(),
            ])
            .and_where_eq("id", id.to_string())
            .returning(Job::field_names())
            .fetch_one::<_, Job>(self.pool)
            .await?;

        Ok(job)
    }
}

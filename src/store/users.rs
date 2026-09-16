use uuid::Uuid;

use crate::{
    models::{users::User, DbBmc},
    services::users::NewUser,
    store::{error::StoreError, Store},
};
use sqlx::{
    types::{chrono::DateTime, time::OffsetDateTime},
    FromRow,
};

use super::error::Result;

impl<'a> Store<'a> {
    pub async fn create_user(&'a self, input: NewUser) -> Result<User> {
        let (id, created_at, email) = sqlb::insert()
            .table(User::TABLE)
            .data(vec![
                ("name", input.name.as_ref()).into(),
                ("email", input.email.as_ref()).into(),
                ("password_hash", input.passward_hash.as_str()).into(),
            ])
            .returning(&["id", "create_at", "email"])
            .fetch_one::<_, (Uuid, OffsetDateTime, String)>(self.pool)
            .await
            .map_err(|err| {
                if let sqlx::Error::Database(db_err) = &err {
                    if db_err.is_unique_violation() {
                        return StoreError::AlreadyExist {
                            entry: User::TABLE,
                            value: "email".into(),
                        };
                    }
                }

                StoreError::DatabaseError(err)
            })?;

        let created_at =
            DateTime::from_timestamp(created_at.unix_timestamp(), created_at.nanosecond())
                .expect("FAILED TO PARSE THE TIME"); //NOTE:E can be improved

        Ok(User {
            id,
            email,
            created_at,
        })
    }
}

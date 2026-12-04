use uuid::Uuid;

use crate::{
    models::{DbBmc, users::User},
    services::users::{NewUser, UserEmail},
    store::{Store, error::StoreError},
};
use sqlx::{
    FromRow,
    types::{chrono::DateTime, time::OffsetDateTime},
};

use super::error::Result;

impl<'a> Store<'a> {
    pub async fn create_user(&'a self, input: NewUser) -> Result<User> {
        let (id, created_at, email, password_hash) = sqlb::insert()
            .table(User::TABLE)
            .data(vec![
                ("name", input.name.as_ref()).into(),
                ("email", input.email.as_ref()).into(),
                ("password_hash", input.password_hash.as_str()).into(),
            ])
            .returning(&["id", "created_at", "email", "password_hash"])
            .fetch_one::<_, (Uuid, OffsetDateTime, String, String)>(self.pool)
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

        Ok(User {
            id,
            email,
            created_at,
            password_hash,
        })
    }

    pub async fn find_user_by_email(&'a self, email: UserEmail) -> Result<Option<User>> {
        let user = sqlb::select()
            .table(User::TABLE)
            .columns(&["id", "email", "created_at", "password_hash"])
            .and_where_eq("email", email.as_ref())
            .fetch_optional::<_, (Uuid, String, OffsetDateTime, String)>(self.pool)
            .await
            .map_err(StoreError::DatabaseError)?;

        if let Some((id, email, created_at, password_hash)) = user {
            Ok(Some(User {
                id,
                email,
                created_at,
                password_hash,
            }))
        } else {
            Ok(None)
        }
    }
}

use axum::response::IntoResponse;

use super::error::{Error, Result};
use crate::{
    api::users::create::CreateUserRequest,
    models::{DbBmc, users::User},
    startup::AppState,
    store::error::StoreError,
};

#[derive(Debug)]
pub enum UsersValidationError {
    InvalidName,
    InvalidEmail,
    InvalidPassword,
    EmailAlreadyUsed,
}
impl IntoResponse for UsersValidationError {
    fn into_response(self) -> axum::response::Response {
        let msg = match self {
            UsersValidationError::InvalidName => "INVALID_NAME",
            UsersValidationError::InvalidEmail => "INVALID_EMAIL",
            UsersValidationError::InvalidPassword => "INVALID_PASSWORD",
            UsersValidationError::EmailAlreadyUsed => "EMAIL_ALREADY_USED",
        };
        let body = serde_json::json!({
            "error": msg,
        });
        (axum::http::StatusCode::BAD_REQUEST, axum::Json(body)).into_response()
    }
}

pub struct UserName(String);
impl TryFrom<String> for UserName {
    type Error = UsersValidationError;

    fn try_from(value: String) -> core::result::Result<Self, Self::Error> {
        if value.is_empty() {
            Err(UsersValidationError::InvalidName)
        } else {
            Ok(UserName(value))
        }
    }
}
impl AsRef<str> for UserName {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

pub struct UserEmail(String);
impl TryFrom<String> for UserEmail {
    type Error = UsersValidationError;
    fn try_from(value: String) -> core::result::Result<Self, Self::Error> {
        if validator::ValidateEmail::validate_email(&value) {
            Ok(UserEmail(value))
        } else {
            Err(UsersValidationError::InvalidEmail)
        }
    }
}
impl AsRef<str> for UserEmail {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

pub struct UserPassword(String);
impl TryFrom<String> for UserPassword {
    type Error = UsersValidationError;
    fn try_from(value: String) -> core::result::Result<Self, Self::Error> {
        if value.len() == 0 {
            Err(UsersValidationError::InvalidPassword)
        } else {
            Ok(Self(value))
        }
    }
}
impl AsRef<str> for UserPassword {
    fn as_ref(&self) -> &str {
        &self.0
    }
}
impl Into<String> for UserPassword {
    fn into(self) -> String {
        self.0
    }
}

pub struct NewUser {
    pub name: UserName,
    pub email: UserEmail,
    pub password_hash: String,
}

impl NewUser {
    pub async fn from_request(value: CreateUserRequest) -> Result<Self> {
        let name = UserName::try_from(value.name)?;
        let email = UserEmail::try_from(value.email)?;
        let password = UserPassword::try_from(value.password)?;
        let password_hash = crate::crypt::pwd::hash_password(password.into()).await?;

        Ok(Self {
            name,
            email,
            password_hash,
        })
    }
}

pub async fn create_user(
    state: &AppState,
    request: CreateUserRequest,
) -> crate::services::error::Result<User> {
    let new_user = NewUser::from_request(request).await?;
    let store = state.get_store();
    let user = store.create_user(new_user).await.map_err(|e| match e {
        StoreError::AlreadyExist {
            ref entry,
            ref value,
        } => {
            if *entry == User::TABLE && value == "email" {
                UsersValidationError::EmailAlreadyUsed.into()
            } else {
                Error::Store(e)
            }
        }
        _ => Error::Store(e),
    })?;
    Ok(user)
}

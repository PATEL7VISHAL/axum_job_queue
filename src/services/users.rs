use sqlx::error;

use super::error::{Error, Result};
use crate::{
    api::users::create::CreateUserRequest, models::users::User, startup::AppState,
    store::error::StoreError,
};

#[derive(Debug)]
pub enum UsersValidationError {
    InvalidName,
    InvalidEmail,
    EmailAlreadyUsed,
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

pub struct NewUser {
    pub name: UserName,
    pub email: UserEmail,
    pub passward_hash: String,
}
impl TryFrom<CreateUserRequest> for NewUser {
    type Error = UsersValidationError;
    fn try_from(value: CreateUserRequest) -> core::result::Result<Self, Self::Error> {
        Ok(Self {
            name: UserName::try_from(value.name)?,
            email: UserEmail::try_from(value.email)?,
            passward_hash: value.password.to_string(),
        })
    }
}

pub async fn create_user(
    state: &AppState,
    request: CreateUserRequest,
) -> crate::services::error::Result<User> {
    let new_user = NewUser::try_from(request)?;

    let store = state.get_store();
    let user = store.create_user(new_user).await?;
    Ok(user)
}

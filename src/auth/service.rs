use crate::{
    api::auth::login::LoginUserResponse,
    auth::error::{
        AuthError::{self},
        Result,
    },
    crypt::pwd::verify_password,
    services::users::{UserEmail, UserPassword},
    startup::AppState,
};

pub async fn login(
    state: &AppState,
    email: &str,
    password: &str,
) -> Result<(axum::http::HeaderMap, LoginUserResponse)> {
    let email = UserEmail::try_from(email.to_string())?;
    let user = state
        .get_store()
        .find_user_by_email(email)
        .await?
        .ok_or(AuthError::InvalidCredentials)?;

    let password = UserPassword::try_from(password.to_string())?;
    let is_pwd_valid = verify_password(password.into(), user.password_hash).await?;
    if !is_pwd_valid {
        return Err(AuthError::InvalidCredentials);
    }
    let token = state.token_service.generate(user.id)?;
    let headers = state.token_service.generate_cookie(&token)?;
    Ok((
        headers,
        LoginUserResponse {
            token_type: "cookie".to_string(),
            expires_in: state.token_service.get_jwt_expiration_seconds(),
        },
    ))
}

pub async fn logout(state: &AppState) -> Result<axum::http::HeaderMap> {
    let headers = state.token_service.remove_cookie()?;
    Ok(headers)
}

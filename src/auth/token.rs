use axum::http::HeaderMap;
use sqlx::types::time::OffsetDateTime;
use uuid::Uuid;

use crate::auth::{
    ACCESS_TOKEN_COOKIE,
    error::{AuthError, Result},
};
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use std::sync::Arc;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct Claims {
    pub sub: Uuid,
    pub exp: usize,
    pub iat: usize,
}

#[derive(Clone)]
pub struct TokenService {
    jwt_secret: Arc<str>,
    jwt_expiration_seconds: u64,
}

impl TokenService {
    pub fn new(jwt_secret: String, jwt_expiration_seconds: u64) -> Self {
        TokenService {
            jwt_secret: Arc::from(jwt_secret),
            jwt_expiration_seconds,
        }
    }

    pub fn get_jwt_expiration_seconds(&self) -> u64 {
        self.jwt_expiration_seconds
    }

    pub fn generate(&self, user_id: Uuid) -> Result<String> {
        let now = OffsetDateTime::now_utc().unix_timestamp() as usize;
        let claim = Claims {
            sub: user_id,
            exp: now + self.jwt_expiration_seconds as usize,
            iat: now,
        };

        let token = encode(
            &Header::new(jsonwebtoken::Algorithm::HS256),
            &claim,
            &EncodingKey::from_secret(self.jwt_secret.as_bytes()),
        )
        .map_err(|_| AuthError::TokenGenerationFailed)?;
        Ok(token)
    }

    pub fn verify(&self, token: &str) -> Result<Claims> {
        let mut validation = Validation::new(jsonwebtoken::Algorithm::HS256);
        validation.validate_exp = true;

        let claim = decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.jwt_secret.as_bytes()),
            &validation,
        )
        .map(|data| data.claims)
        .map_err(|_| AuthError::UnAuthorized)?;

        Ok(claim)
    }

    pub fn build_cookie(&self, token: &str, expiration_seconds: u64) -> String {
        format!(
            // "{}={}; HttpOnly; Secure; SameSite=Lax; Path=/; Max-Age={}",
            "{}={}; HttpOnly; SameSite=Lax; Path=/; Max-Age={}",
            ACCESS_TOKEN_COOKIE, token, expiration_seconds
        )
    }

    pub fn generate_cookie(&self, token: &str) -> Result<HeaderMap> {
        let cookie = self.build_cookie(token, self.jwt_expiration_seconds);
        let mut headers = HeaderMap::new();
        headers.insert(
            axum::http::header::SET_COOKIE,
            cookie
                .parse()
                .map_err(|_| AuthError::CookieGenerationFailed)?,
        );
        return Ok(headers);
    }

    pub fn remove_cookie(&self) -> Result<HeaderMap> {
        let mut headers = HeaderMap::new();
        let cookie = self.build_cookie("", 0);
        headers.insert(
            axum::http::header::SET_COOKIE,
            cookie
                .parse()
                .map_err(|_| AuthError::CookieGenerationFailed)?,
        );
        return Ok(headers);
    }
}

// JWE [JSON Web Encryption] also a thing to consider, but for now we will just use JWT which is simpler and more common.

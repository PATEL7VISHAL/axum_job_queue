use argon2::{Argon2, PasswordHasher, PasswordVerifier, password_hash::phc::PasswordHash};
use rand_core::CryptoRng;

use super::error::{Error, Result};

/// Hash a plain-text password using Argon2id (runs on a blocking thread).
pub async fn hash_password(password: String) -> Result<String> {
    tokio::task::spawn_blocking(move || {
        let argon2 = Argon2::default(); // Uses Argon2id v19 by default

        argon2
            .hash_password(password.as_bytes())
            .map(|hash| hash.to_string())
            .map_err(|_| Error::PasswordHashFailed)
    })
    .await
    .map_err(|_| Error::TaskJoinFailed)?
}

/// Verify a plain-text password against a stored PHC hash string.
pub async fn verify_password(password: String, password_hash: String) -> Result<bool> {
    tokio::task::spawn_blocking(move || {
        let parsed_hash =
            PasswordHash::new(&password_hash).map_err(|_| Error::InvalidHashFormat)?;

        Ok(Argon2::default()
            .verify_password(password.as_bytes(), &parsed_hash)
            .is_ok())
    })
    .await
    .map_err(|_| Error::TaskJoinFailed)?
}

#[cfg(test)]
mod crypt_test {
    use super::*;
    #[tokio::test]
    async fn test_hash_and_verify_password_pass() -> Result<()> {
        let password = "my_secure_password".to_string();
        let hashed_password = hash_password(password.clone()).await?;
        assert_ne!(password, hashed_password);
        Ok(())
    }

    #[tokio::test]
    async fn test_hash_and_verify_password_fail() -> Result<()> {
        let password = "my_secure_password".to_string();
        let hashed_password = hash_password(password.clone()).await?;
        let wrong_password = "wrong_password".to_string();
        let is_valid = verify_password(wrong_password, hashed_password).await?;
        assert!(!is_valid);
        Ok(())
    }
}

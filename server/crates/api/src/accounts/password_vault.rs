use argon2::Argon2;
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use tokio::sync::{Semaphore, SemaphorePermit};
use tokio::task;

use crate::ApiError;

pub struct PasswordVault {
    working_places: Semaphore,
    hash_of_nobody: String,
}

impl PasswordVault {
    const SIMULTANEOUS_HASHES: usize = 4;
    const PASSWORD_OF_NOBODY: &'static str = "nobody has this account";

    pub fn new() -> PasswordVault {
        PasswordVault {
            working_places: Semaphore::new(PasswordVault::SIMULTANEOUS_HASHES),
            hash_of_nobody: PasswordVault::hash_now(PasswordVault::PASSWORD_OF_NOBODY)
                .unwrap_or_default(),
        }
    }

    pub async fn hash(&self, password: String) -> Result<String, ApiError> {
        let _working_place: SemaphorePermit<'_> = self
            .working_places
            .acquire()
            .await
            .map_err(ApiError::internal)?;
        task::spawn_blocking(move || PasswordVault::hash_now(&password))
            .await
            .map_err(ApiError::internal)?
    }

    pub async fn is_correct(
        &self,
        password: String,
        stored_hash: Option<String>,
    ) -> Result<bool, ApiError> {
        let _working_place: SemaphorePermit<'_> = self
            .working_places
            .acquire()
            .await
            .map_err(ApiError::internal)?;
        let does_account_exist: bool = stored_hash.is_some();
        let password_hash: String = stored_hash.unwrap_or_else(|| self.hash_of_nobody.clone());
        let is_match: bool =
            task::spawn_blocking(move || PasswordVault::matches_now(&password, &password_hash))
                .await
                .map_err(ApiError::internal)??;
        Ok(does_account_exist && is_match)
    }

    fn hash_now(password: &str) -> Result<String, ApiError> {
        let password_hash: PasswordHash = Argon2::default()
            .hash_password(password.as_bytes())
            .map_err(ApiError::internal)?;
        Ok(password_hash.to_string())
    }

    fn matches_now(password: &str, password_hash: &str) -> Result<bool, ApiError> {
        let parsed_hash: PasswordHash =
            PasswordHash::new(password_hash).map_err(ApiError::internal)?;
        Ok(Argon2::default()
            .verify_password(password.as_bytes(), &parsed_hash)
            .is_ok())
    }
}

impl Default for PasswordVault {
    fn default() -> PasswordVault {
        PasswordVault::new()
    }
}

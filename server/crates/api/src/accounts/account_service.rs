use std::net::IpAddr;

use chrono::{DateTime, Duration, Utc};
use sqlx::PgPool;

use crate::ApiError;
use crate::accounts::{
    Credentials, LoginLimiter, PasswordVault, SessionToken, SignedInAccount, UserAccount, UserID,
};

pub struct AccountService {
    database: PgPool,
    password_vault: PasswordVault,
    login_limiter: LoginLimiter,
}

#[derive(sqlx::FromRow)]
struct StoredAccount {
    id: UserID,
    username: String,
    password_hash: String,
}

impl AccountService {
    const SESSION_LIFETIME_IN_DAYS: i64 = 30;

    pub fn new(database: PgPool) -> AccountService {
        AccountService {
            database,
            password_vault: PasswordVault::new(),
            login_limiter: LoginLimiter::new(),
        }
    }

    pub async fn register(
        &self,
        credentials: Credentials,
        address: IpAddr,
    ) -> Result<SignedInAccount, ApiError> {
        credentials.check_for_registration()?;
        self.login_limiter.check_registration(address)?;
        let password_hash: String = self.password_vault.hash(credentials.password).await?;

        let inserted_user: Result<UserAccount, sqlx::Error> = sqlx::query_as::<_, UserAccount>(
            "INSERT INTO users (username, password_hash) VALUES ($1, $2) RETURNING id, username",
        )
        .bind(&credentials.username)
        .bind(password_hash)
        .fetch_one(&self.database)
        .await;
        match inserted_user {
            Ok(user) => self.open_session(user).await,
            Err(sqlx::Error::Database(source)) if source.is_unique_violation() => {
                Err(ApiError::Conflict {
                    message: format!("The username {} is taken", credentials.username),
                })
            }
            Err(source) => Err(ApiError::Database(source)),
        }
    }

    pub async fn log_in(
        &self,
        credentials: Credentials,
        address: IpAddr,
    ) -> Result<SignedInAccount, ApiError> {
        if credentials.is_password_too_long() {
            return Err(ApiError::WrongCredentials);
        }
        self.login_limiter
            .check_login(&credentials.username, address)?;

        let stored_account: Option<StoredAccount> = sqlx::query_as::<_, StoredAccount>(
            "SELECT id, username, password_hash FROM users WHERE lower(username) = lower($1)",
        )
        .bind(&credentials.username)
        .fetch_optional(&self.database)
        .await?;
        let stored_hash: Option<String> = stored_account
            .as_ref()
            .map(|account: &StoredAccount| account.password_hash.clone());
        let is_password_correct: bool = self
            .password_vault
            .is_correct(credentials.password, stored_hash)
            .await?;

        match stored_account {
            Some(stored_account) if is_password_correct => {
                self.login_limiter
                    .record_success(&credentials.username, address);
                self.delete_expired_sessions().await?;
                self.open_session(UserAccount {
                    id: stored_account.id,
                    username: stored_account.username,
                })
                .await
            }
            _ => {
                self.login_limiter
                    .record_failure(&credentials.username, address);
                Err(ApiError::WrongCredentials)
            }
        }
    }

    pub async fn log_out(&self, session_token: &SessionToken) -> Result<(), ApiError> {
        sqlx::query("DELETE FROM sessions WHERE token_hash = $1")
            .bind(session_token.hash())
            .execute(&self.database)
            .await?;
        Ok(())
    }

    pub async fn find_by_token(
        &self,
        session_token: &SessionToken,
    ) -> Result<UserAccount, ApiError> {
        sqlx::query_as::<_, UserAccount>(
            "SELECT users.id, users.username
             FROM sessions JOIN users ON users.id = sessions.user_id
             WHERE sessions.token_hash = $1 AND sessions.expires_at > now()",
        )
        .bind(session_token.hash())
        .fetch_optional(&self.database)
        .await?
        .ok_or(ApiError::NotAuthenticated)
    }

    async fn open_session(&self, user: UserAccount) -> Result<SignedInAccount, ApiError> {
        let session_token: SessionToken = SessionToken::generate()?;
        let expires_at: DateTime<Utc> =
            Utc::now() + Duration::days(AccountService::SESSION_LIFETIME_IN_DAYS);
        sqlx::query("INSERT INTO sessions (token_hash, user_id, expires_at) VALUES ($1, $2, $3)")
            .bind(session_token.hash())
            .bind(user.id)
            .bind(expires_at)
            .execute(&self.database)
            .await?;
        Ok(SignedInAccount {
            session_token: session_token.text().to_string(),
            user,
        })
    }

    async fn delete_expired_sessions(&self) -> Result<(), ApiError> {
        sqlx::query("DELETE FROM sessions WHERE expires_at <= now()")
            .execute(&self.database)
            .await?;
        Ok(())
    }
}

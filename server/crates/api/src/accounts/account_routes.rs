use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};

use crate::accounts::{
    AccountService, AuthenticatedUser, ClientAddress, Credentials, SignedInAccount, UserAccount,
};
use crate::{ApiError, ApplicationState, JsonBody};

pub struct AccountRoutes;

impl AccountRoutes {
    pub fn create() -> Router<ApplicationState> {
        Router::new()
            .route("/auth/register", post(AccountRoutes::register))
            .route("/auth/login", post(AccountRoutes::log_in))
            .route("/auth/logout", post(AccountRoutes::log_out))
            .route("/auth/me", get(AccountRoutes::show_account))
    }

    async fn register(
        State(account_service): State<Arc<AccountService>>,
        ClientAddress(address): ClientAddress,
        JsonBody(credentials): JsonBody<Credentials>,
    ) -> Result<(StatusCode, Json<SignedInAccount>), ApiError> {
        let account: SignedInAccount = account_service.register(credentials, address).await?;
        Ok((StatusCode::CREATED, Json(account)))
    }

    async fn log_in(
        State(account_service): State<Arc<AccountService>>,
        ClientAddress(address): ClientAddress,
        JsonBody(credentials): JsonBody<Credentials>,
    ) -> Result<Json<SignedInAccount>, ApiError> {
        Ok(Json(account_service.log_in(credentials, address).await?))
    }

    async fn log_out(
        State(account_service): State<Arc<AccountService>>,
        user: AuthenticatedUser,
    ) -> Result<StatusCode, ApiError> {
        account_service.log_out(&user.session_token).await?;
        Ok(StatusCode::NO_CONTENT)
    }

    async fn show_account(user: AuthenticatedUser) -> Json<UserAccount> {
        Json(user.account)
    }
}

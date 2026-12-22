use axum::extract::FromRequestParts;
use axum::http::header;
use axum::http::request::Parts;

use crate::accounts::{SessionToken, UserAccount};
use crate::{ApiError, ApplicationState};

pub struct AuthenticatedUser {
    pub account: UserAccount,
    pub session_token: SessionToken,
}

impl AuthenticatedUser {
    const SCHEME: &'static str = "Bearer ";
}

impl FromRequestParts<ApplicationState> for AuthenticatedUser {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &ApplicationState,
    ) -> Result<AuthenticatedUser, ApiError> {
        let session_token: SessionToken = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|header_value| header_value.to_str().ok())
            .and_then(|text| text.strip_prefix(AuthenticatedUser::SCHEME))
            .map(SessionToken::from_text)
            .ok_or(ApiError::NotAuthenticated)?;
        let account: UserAccount = state.account_service.find_by_token(&session_token).await?;
        Ok(AuthenticatedUser {
            account,
            session_token,
        })
    }
}

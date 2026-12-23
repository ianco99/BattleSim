use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use thiserror::Error;
use ts_rs::TS;

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("Sign in first")]
    NotAuthenticated,
    #[error("The username or the password is wrong")]
    WrongCredentials,
    #[error("Too many attempts. Try again in {retry_after_seconds} seconds")]
    TooManyAttempts { retry_after_seconds: u64 },
    #[error("{message}")]
    Forbidden { message: String },
    #[error("{message}")]
    NotFound { message: String },
    #[error("{message}")]
    Conflict { message: String },
    #[error("{message}")]
    InvalidInput { message: String },
    #[error("The database failed")]
    Database(#[from] sqlx::Error),
    #[error("The server failed")]
    Internal { reason: String },
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct ErrorBody {
    pub message: String,
}

impl ApiError {
    pub fn status_code(&self) -> StatusCode {
        match self {
            ApiError::NotAuthenticated | ApiError::WrongCredentials => StatusCode::UNAUTHORIZED,
            ApiError::TooManyAttempts { .. } => StatusCode::TOO_MANY_REQUESTS,
            ApiError::Forbidden { .. } => StatusCode::FORBIDDEN,
            ApiError::NotFound { .. } => StatusCode::NOT_FOUND,
            ApiError::Conflict { .. } => StatusCode::CONFLICT,
            ApiError::InvalidInput { .. } => StatusCode::UNPROCESSABLE_ENTITY,
            ApiError::Database(_) | ApiError::Internal { .. } => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    pub fn report(&self) {
        match self {
            ApiError::Database(source) => tracing::error!(%source, "a query failed"),
            ApiError::Internal { reason } => tracing::error!(%reason, "a request failed"),
            _ => {}
        }
    }

    pub fn invalid_input(message: impl ToString) -> ApiError {
        ApiError::InvalidInput {
            message: message.to_string(),
        }
    }

    pub fn not_found(message: impl ToString) -> ApiError {
        ApiError::NotFound {
            message: message.to_string(),
        }
    }

    pub fn internal(reason: impl ToString) -> ApiError {
        ApiError::Internal {
            reason: reason.to_string(),
        }
    }
}

impl From<JsonRejection> for ApiError {
    fn from(rejection: JsonRejection) -> ApiError {
        ApiError::invalid_input(rejection.body_text())
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        self.report();
        let body: Json<ErrorBody> = Json(ErrorBody {
            message: self.to_string(),
        });
        let mut response: Response = (self.status_code(), body).into_response();
        if let ApiError::TooManyAttempts {
            retry_after_seconds,
        } = self
        {
            response
                .headers_mut()
                .insert(header::RETRY_AFTER, HeaderValue::from(retry_after_seconds));
        }
        response
    }
}

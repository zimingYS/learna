use thiserror::Error;

use crate::shared::error::{ApiError, FieldError};

/// Domain errors for the accounts module.
#[derive(Debug, Error)]
pub enum AccountsError {
    #[error("validation failed")]
    Validation(Vec<FieldError>),
    #[error("email already registered")]
    EmailTaken,
    #[error("invalid credentials")]
    InvalidCredentials,
    #[error("unauthorized")]
    Unauthorized,
    #[error("internal accounts error: {message}")]
    Internal { message: String },
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
}

impl AccountsError {
    pub fn internal(message: impl Into<String>) -> Self {
        Self::Internal {
            message: message.into(),
        }
    }

    /// Convert to the public HTTP error contract, attaching the request ID.
    pub fn into_api_error(self, request_id: &str) -> ApiError {
        match self {
            Self::Validation(details) => ApiError::validation(details).with_request_id(request_id),
            Self::EmailTaken => ApiError::email_taken().with_request_id(request_id),
            Self::InvalidCredentials => ApiError::invalid_credentials().with_request_id(request_id),
            Self::Unauthorized => ApiError::unauthorized().with_request_id(request_id),
            Self::Database(error) => {
                tracing::error!(%error, "database error in accounts module");
                ApiError::internal().with_request_id(request_id)
            }
            Self::Internal { message } => {
                tracing::error!(%message, "internal error in accounts module");
                ApiError::internal().with_request_id(request_id)
            }
        }
    }
}

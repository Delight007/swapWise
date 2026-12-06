use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;
use uuid::Uuid;

/// Stable API error codes (docs/08_API_CONTRACTS.md §2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    Validation,
    NotFound,
    ProviderUnavailable,
    ProviderRateLimited,
    ProviderTimeout,
    InvalidProviderResponse,
    DataStale,
    DataConflict,
    Unauthorized,
    Forbidden,
    Database,
    RequestTimeout,
    Internal,
}

/// Every error code the API can emit. Kept in sync with the canonical
/// registry `packages/api-contracts/error-codes.json` — a unit test asserts
/// equality so the two cannot drift.
pub const ALL_ERROR_CODES: &[ErrorCode] = &[
    ErrorCode::Validation,
    ErrorCode::NotFound,
    ErrorCode::ProviderUnavailable,
    ErrorCode::ProviderRateLimited,
    ErrorCode::ProviderTimeout,
    ErrorCode::InvalidProviderResponse,
    ErrorCode::DataStale,
    ErrorCode::DataConflict,
    ErrorCode::Unauthorized,
    ErrorCode::Forbidden,
    ErrorCode::Database,
    ErrorCode::RequestTimeout,
    ErrorCode::Internal,
];

impl ErrorCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Validation => "VALIDATION_ERROR",
            Self::NotFound => "NOT_FOUND",
            Self::ProviderUnavailable => "PROVIDER_UNAVAILABLE",
            Self::ProviderRateLimited => "PROVIDER_RATE_LIMITED",
            Self::ProviderTimeout => "PROVIDER_TIMEOUT",
            Self::InvalidProviderResponse => "INVALID_PROVIDER_RESPONSE",
            Self::DataStale => "DATA_STALE",
            Self::DataConflict => "DATA_CONFLICT",
            Self::Unauthorized => "UNAUTHORIZED",
            Self::Forbidden => "FORBIDDEN",
            Self::Database => "DATABASE_ERROR",
            Self::RequestTimeout => "REQUEST_TIMEOUT",
            Self::Internal => "INTERNAL_ERROR",
        }
    }

    fn status(self) -> StatusCode {
        match self {
            Self::Validation => StatusCode::BAD_REQUEST,
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::Forbidden => StatusCode::FORBIDDEN,
            Self::ProviderRateLimited => StatusCode::TOO_MANY_REQUESTS,
            Self::ProviderTimeout | Self::ProviderUnavailable => StatusCode::BAD_GATEWAY,
            Self::RequestTimeout => StatusCode::REQUEST_TIMEOUT,
            Self::InvalidProviderResponse | Self::DataConflict | Self::DataStale => {
                StatusCode::UNPROCESSABLE_ENTITY
            }
            Self::Database | Self::Internal => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn retryable(self) -> bool {
        matches!(
            self,
            Self::ProviderUnavailable
                | Self::ProviderRateLimited
                | Self::ProviderTimeout
                | Self::Database
                | Self::RequestTimeout
        )
    }
}

/// Typed application error. Route handlers return this; it maps to the
/// standard error envelope. Never leaks internals, SQL, or secrets.
/// Variants are constructed as endpoints land; allow dead_code until then.
#[allow(dead_code)]
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("validation error: {0}")]
    Validation(String),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("provider unavailable: {0}")]
    ProviderUnavailable(String),
    #[error("provider rate limited: {0}")]
    ProviderRateLimited(String),
    #[error("provider timeout: {0}")]
    ProviderTimeout(String),
    #[error("invalid provider response: {0}")]
    InvalidProviderResponse(String),
    #[error("data stale: {0}")]
    DataStale(String),
    #[error("data conflict: {0}")]
    DataConflict(String),
    #[error("unauthorized")]
    Unauthorized,
    #[error("forbidden")]
    Forbidden,
    #[error("database error")]
    Database(#[source] anyhow::Error),
    #[error("request timeout")]
    RequestTimeout,
    #[error("internal error")]
    Internal(#[source] anyhow::Error),
}

impl AppError {
    fn code(&self) -> ErrorCode {
        match self {
            Self::Validation(_) => ErrorCode::Validation,
            Self::NotFound(_) => ErrorCode::NotFound,
            Self::ProviderUnavailable(_) => ErrorCode::ProviderUnavailable,
            Self::ProviderRateLimited(_) => ErrorCode::ProviderRateLimited,
            Self::ProviderTimeout(_) => ErrorCode::ProviderTimeout,
            Self::InvalidProviderResponse(_) => ErrorCode::InvalidProviderResponse,
            Self::DataStale(_) => ErrorCode::DataStale,
            Self::DataConflict(_) => ErrorCode::DataConflict,
            Self::Unauthorized => ErrorCode::Unauthorized,
            Self::Forbidden => ErrorCode::Forbidden,
            Self::Database(_) => ErrorCode::Database,
            Self::RequestTimeout => ErrorCode::RequestTimeout,
            Self::Internal(_) => ErrorCode::Internal,
        }
    }

    fn public_message(&self) -> String {
        match self {
            Self::Validation(m) => m.clone(),
            Self::NotFound(m) => m.clone(),
            Self::ProviderUnavailable(_) => {
                "A data provider is temporarily unavailable.".to_string()
            }
            Self::ProviderRateLimited(_) => "Rate limit reached. Please retry shortly.".to_string(),
            Self::ProviderTimeout(_) => "A data provider timed out.".to_string(),
            Self::InvalidProviderResponse(_) => {
                "A data provider returned an unexpected response.".to_string()
            }
            Self::DataStale(m) => m.clone(),
            Self::DataConflict(m) => m.clone(),
            Self::Unauthorized => "Authentication required.".to_string(),
            Self::Forbidden => "You do not have access to this resource.".to_string(),
            Self::RequestTimeout => "The request timed out.".to_string(),
            Self::Database(_) | Self::Internal(_) => "An internal error occurred.".to_string(),
        }
    }
}

#[derive(Serialize)]
struct ErrorBody {
    error: ErrorDetail,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ErrorDetail {
    code: &'static str,
    message: String,
    request_id: String,
    retryable: bool,
    details: Option<serde_json::Value>,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let code = self.code();
        let request_id = Uuid::new_v4().to_string();

        tracing::warn!(
            error_code = code.as_str(),
            request_id = %request_id,
            error = %self,
            "request failed"
        );

        let body = ErrorBody {
            error: ErrorDetail {
                code: code.as_str(),
                message: self.public_message(),
                request_id,
                retryable: code.retryable(),
                details: None,
            },
        };

        (code.status(), Json(body)).into_response()
    }
}

pub type ApiResult<T> = Result<T, AppError>;

#[cfg(test)]
mod tests {
    use super::*;

    /// The canonical registry lives in the shared contracts package; the
    /// Rust error codes must match it exactly (docs/08 + Phase 1.3).
    #[test]
    fn error_codes_match_canonical_registry() {
        let registry: Vec<String> = serde_json::from_str(include_str!(
            "../../../packages/api-contracts/error-codes.json"
        ))
        .expect("error-codes.json must be a JSON array of strings");

        let mut ours: Vec<String> = ALL_ERROR_CODES
            .iter()
            .map(|c| c.as_str().to_string())
            .collect();
        ours.sort();
        let mut theirs = registry;
        theirs.sort();

        assert_eq!(ours, theirs);
    }
}

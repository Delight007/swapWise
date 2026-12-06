use axum::body::Body;
use axum::extract::rejection::BytesRejection;
use axum::extract::FromRequest;
use axum::http::{header, Request, StatusCode};
use serde::de::DeserializeOwned;

use crate::errors::AppError;

/// JSON body extractor that maps every rejection to the standard API error
/// envelope instead of axum's plain-text defaults.
///
/// - Non-JSON content type → VALIDATION_ERROR
/// - Malformed JSON / type mismatch → VALIDATION_ERROR
/// - Body over DefaultBodyLimit → VALIDATION_ERROR ("too large")
pub struct ApiJson<T>(pub T);

impl<T, S> FromRequest<S> for ApiJson<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request(req: Request<Body>, state: &S) -> Result<Self, Self::Rejection> {
        let is_json = req
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .map(|v| {
                v.split(';')
                    .next()
                    .unwrap_or("")
                    .trim()
                    .eq_ignore_ascii_case("application/json")
            })
            .unwrap_or(false);
        if !is_json {
            return Err(AppError::Validation(
                "Content-Type must be application/json.".to_string(),
            ));
        }

        let bytes = match axum::body::Bytes::from_request(req, state).await {
            Ok(b) => b,
            Err(rejection) => return Err(map_bytes_rejection(rejection)),
        };

        serde_json::from_slice(&bytes)
            .map(ApiJson)
            .map_err(|e| AppError::Validation(format!("Invalid JSON body: {e}")))
    }
}

fn map_bytes_rejection(rejection: BytesRejection) -> AppError {
    match rejection.status() {
        StatusCode::PAYLOAD_TOO_LARGE => {
            AppError::Validation("Request body is too large.".to_string())
        }
        _ => AppError::Validation("Could not read request body.".to_string()),
    }
}

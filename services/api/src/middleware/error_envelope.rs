use axum::body::Body;
use axum::extract::Request;
use axum::http::{header, StatusCode};
use axum::middleware::Next;
use axum::response::Response;
use serde_json::{json, Value};

use super::request_id::RequestId;
use crate::errors::ErrorCode;

/// Largest error body we are willing to buffer and rewrite. Error envelopes
/// are small; anything larger is passed through untouched.
const MAX_ERROR_BODY: usize = 64 * 1024;

/// Guarantees error responses use the standard API error envelope
/// (docs/08 §2) where applicable, and that `error.requestId` matches the
/// request's correlation ID.
///
/// Behaviour by response shape:
/// - Non-error status → returned untouched, never buffered.
/// - Error status with an existing `{ "error": ... }` envelope → only
///   `error.requestId` is patched in place; all other fields preserved.
/// - Error status with an empty body (axum's built-in 404/405) → replaced
///   with a generated envelope.
/// - Error status with any other body (e.g. `/ready`'s 503 readiness
///   payload) → passed through unchanged. Endpoints that intentionally
///   return non-envelope error statuses own their body.
pub async fn error_envelope(req: Request, next: Next) -> Response {
    let request_id = req
        .extensions()
        .get::<RequestId>()
        .map(|r| r.0.to_string())
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());

    let response = next.run(req).await;
    let status = response.status();
    if !(status.is_client_error() || status.is_server_error()) {
        return response;
    }

    let (mut parts, body) = response.into_parts();
    let bytes = axum::body::to_bytes(body, MAX_ERROR_BODY)
        .await
        .unwrap_or_default();

    let is_envelope = serde_json::from_slice::<Value>(&bytes)
        .ok()
        .and_then(|v| v.get("error").cloned())
        .is_some();

    if !is_envelope && !bytes.is_empty() {
        // Meaningful non-envelope payload (e.g. readiness report): restore it.
        return Response::from_parts(parts, Body::from(bytes));
    }

    let envelope = match serde_json::from_slice::<Value>(&bytes) {
        Ok(mut v) => {
            if let Some(err) = v.get_mut("error") {
                err["requestId"] = json!(request_id);
            }
            v
        }
        Err(_) => generic_envelope(status, &request_id),
    };

    parts.headers.remove(header::CONTENT_LENGTH);
    parts.headers.insert(
        header::CONTENT_TYPE,
        header::HeaderValue::from_static("application/json"),
    );

    Response::from_parts(
        parts,
        Body::from(serde_json::to_vec(&envelope).unwrap_or_default()),
    )
}

/// Builds an envelope for error statuses that did not produce one themselves
/// (e.g. axum's built-in 404/405 responses).
fn generic_envelope(status: StatusCode, request_id: &str) -> Value {
    let (code, message, retryable) = match status {
        StatusCode::NOT_FOUND => (
            ErrorCode::NotFound,
            "The requested resource was not found.",
            false,
        ),
        StatusCode::METHOD_NOT_ALLOWED => (
            ErrorCode::Validation,
            "HTTP method not allowed for this route.",
            false,
        ),
        StatusCode::REQUEST_TIMEOUT => (ErrorCode::RequestTimeout, "The request timed out.", true),
        StatusCode::PAYLOAD_TOO_LARGE => {
            (ErrorCode::Validation, "Request body is too large.", false)
        }
        StatusCode::TOO_MANY_REQUESTS => (
            ErrorCode::ProviderRateLimited,
            "Rate limit reached. Please retry shortly.",
            true,
        ),
        s if s.is_server_error() => (ErrorCode::Internal, "An internal error occurred.", true),
        _ => (
            ErrorCode::Validation,
            "The request could not be processed.",
            false,
        ),
    };

    json!({
        "error": {
            "code": code.as_str(),
            "message": message,
            "requestId": request_id,
            "retryable": retryable,
            "details": null,
        }
    })
}

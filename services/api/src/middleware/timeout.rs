use std::time::Duration;

use axum::extract::{Request, State};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::errors::AppError;
use crate::state::AppState;

/// Global request timeout backstop. Provider calls get tighter per-call
/// timeouts inside their adapters; this guards the whole request.
///
/// Implemented as a custom middleware rather than tower-http's TimeoutLayer
/// because TimeoutLayer returns a bare 408 with an empty body, which would
/// bypass the standard error envelope. This returns AppError::RequestTimeout,
/// which flows through the error-envelope middleware like every other error.
pub async fn request_timeout(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let timeout = Duration::from_millis(state.config.request_timeout_ms);
    match tokio::time::timeout(timeout, next.run(req)).await {
        Ok(response) => response,
        Err(_) => AppError::RequestTimeout.into_response(),
    }
}

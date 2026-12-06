use std::time::Duration;

use axum::extract::DefaultBodyLimit;
use axum::http::{header, HeaderValue, Method};
use axum::middleware;
use axum::response::IntoResponse;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

use crate::middleware::{error_envelope, request_id, security_headers, timeout};
use crate::routes;
use crate::state::AppState;

/// Global request body cap (docs/11 §5: bounded request sizes).
const MAX_BODY_BYTES: usize = 1024 * 1024; // 1 MB

/// Builds the application router.
///
/// Middleware order (outermost → innermost):
///   TraceLayer → request_id → security_headers → error_envelope → timeout
///   → CORS → body limit → routes
/// Later `.layer()` calls wrap earlier ones.
pub fn build_router(state: AppState) -> axum::Router {
    let cors = CorsLayer::new()
        .allow_origin(
            state
                .config
                .cors_allowed_origins
                .iter()
                .filter_map(|o| o.parse::<HeaderValue>().ok())
                .collect::<Vec<_>>(),
        )
        .allow_methods([Method::GET, Method::POST, Method::DELETE, Method::OPTIONS])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION])
        .max_age(Duration::from_secs(3600));

    axum::Router::new()
        .merge(routes::health::router())
        .nest("/api/v1", routes::v1::router())
        .fallback(not_found)
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .layer(cors)
        .layer(middleware::from_fn_with_state(
            state.clone(),
            timeout::request_timeout,
        ))
        .layer(middleware::from_fn(error_envelope::error_envelope))
        .layer(middleware::from_fn(security_headers::security_headers))
        .layer(middleware::from_fn(request_id::request_id))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(|request: &axum::extract::Request| {
                    tracing::info_span!(
                        "http_request",
                        method = %request.method(),
                        uri = %request.uri(),
                    )
                })
                .on_response(
                    |response: &axum::response::Response,
                     latency: Duration,
                     _span: &tracing::Span| {
                        tracing::info!(
                            status = response.status().as_u16(),
                            latency_ms = latency.as_millis() as u64,
                            "request completed"
                        );
                    },
                ),
        )
        .with_state(state)
}

/// 404 fallback producing the standard error envelope.
async fn not_found() -> axum::response::Response {
    crate::errors::AppError::NotFound("The requested resource was not found.".to_string())
        .into_response()
}

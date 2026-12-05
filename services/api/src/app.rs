use std::time::Duration;

use axum::extract::Request;
use axum::http::{header, HeaderValue, Method};
use axum::response::Response;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

use crate::routes;
use crate::state::AppState;

/// Builds the application router.
///
/// Route handlers must stay thin: parse input, call a service, map the result.
/// No provider parsing or business logic lives here (docs/06 §3).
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
        .merge(routes::router())
        // /api/v1 namespace is mounted here as endpoints are added.
        .nest("/api/v1", axum::Router::new())
        .layer(cors)
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(|request: &Request| {
                    tracing::info_span!(
                        "http_request",
                        method = %request.method(),
                        uri = %request.uri(),
                    )
                })
                .on_response(
                    |response: &Response, latency: Duration, _span: &tracing::Span| {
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

#[cfg(test)]
mod tests {
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    use super::*;
    use crate::config::AppConfig;

    fn test_config() -> AppConfig {
        AppConfig {
            app_env: "test".to_string(),
            host: "127.0.0.1".to_string(),
            port: 0,
            cors_allowed_origins: vec!["http://localhost:3000".to_string()],
            database_url: None,
        }
    }

    fn state_without_db() -> AppState {
        AppState {
            config: test_config(),
            db: None,
        }
    }

    async fn get_json(uri: &str, state: AppState) -> (StatusCode, serde_json::Value) {
        let app = build_router(state);
        let response = app
            .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let json = serde_json::from_slice(&body).unwrap_or(serde_json::Value::Null);
        (status, json)
    }

    #[tokio::test]
    async fn health_returns_ok() {
        let (status, json) = get_json("/health", state_without_db()).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(json["status"], "ok");
        assert_eq!(json["service"], "swapwise-api");
    }

    #[tokio::test]
    async fn ready_without_database_reports_skipped() {
        let (status, json) = get_json("/ready", state_without_db()).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(json["status"], "ready");
        assert_eq!(json["checks"]["database"], "skipped");
    }

    #[tokio::test]
    async fn ready_with_unreachable_database_returns_503() {
        // Port 1 on loopback refuses connections immediately — exercises the
        // "configured but unavailable" path without needing a live database.
        let pool = crate::db::create_pool("postgres://u:p@127.0.0.1:1/db").unwrap();
        let state = AppState {
            config: test_config(),
            db: Some(pool),
        };
        let (status, json) = get_json("/ready", state).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(json["status"], "degraded");
        assert_eq!(json["checks"]["database"], "unavailable");
    }

    #[tokio::test]
    async fn unknown_route_returns_404() {
        let (status, _) = get_json("/does-not-exist", state_without_db()).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }
}

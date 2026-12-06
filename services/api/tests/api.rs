//! Integration tests against the real Axum router (offline — no DB, no
//! providers). Verifies the API foundation contract: error envelope, request
//! ID correlation, security headers, body limits and readiness states.

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use http_body_util::BodyExt;
use tower::ServiceExt;

use swapwise_api::app::build_router;
use swapwise_api::config::AppConfig;
use swapwise_api::state::AppState;

fn test_config() -> AppConfig {
    AppConfig {
        app_env: "test".to_string(),
        host: "127.0.0.1".to_string(),
        port: 0,
        cors_allowed_origins: vec!["http://localhost:3000".to_string()],
        database_url: None,
        request_timeout_ms: 30_000,
    }
}

fn state_without_db() -> AppState {
    AppState {
        config: test_config(),
        db: None,
    }
}

async fn request(
    method: &str,
    uri: &str,
    body: Option<serde_json::Value>,
    state: AppState,
) -> (StatusCode, axum::http::HeaderMap, serde_json::Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    let body_bytes = match body {
        Some(v) => {
            builder = builder.header(header::CONTENT_TYPE, "application/json");
            Body::from(serde_json::to_vec(&v).unwrap())
        }
        None => Body::empty(),
    };
    let app = build_router(state);
    let response = app
        .oneshot(builder.body(body_bytes).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json = serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null);
    (status, headers, json)
}

#[tokio::test]
async fn health_returns_contract_shape() {
    let (status, headers, json) = request("GET", "/health", None, state_without_db()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["status"], "ok");
    assert_eq!(json["service"], "swapwise-api");
    assert!(json["version"].is_string());
    assert!(headers.contains_key("x-request-id"));
}

#[tokio::test]
async fn ready_without_database_reports_skipped() {
    let (status, _, json) = request("GET", "/ready", None, state_without_db()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["status"], "ready");
    assert_eq!(json["checks"]["database"], "skipped");
}

#[tokio::test]
async fn ready_with_unreachable_database_returns_503_envelope() {
    let pool = swapwise_api::db::create_pool("postgres://u:p@127.0.0.1:1/db").unwrap();
    let state = AppState {
        config: test_config(),
        db: Some(pool),
    };
    let (status, headers, json) = request("GET", "/ready", None, state).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(json["status"], "degraded");
    assert_eq!(json["checks"]["database"], "unavailable");
    assert!(headers.contains_key("x-content-type-options"));
    assert_eq!(
        headers.get(header::X_CONTENT_TYPE_OPTIONS).unwrap(),
        "nosniff"
    );
}

#[tokio::test]
async fn unknown_route_returns_envelope_with_matching_request_id() {
    let (status, headers, json) = request("GET", "/does-not-exist", None, state_without_db()).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(json["error"]["code"], "NOT_FOUND");
    assert_eq!(json["error"]["retryable"], false);
    assert_eq!(
        json["error"]["requestId"],
        headers.get("x-request-id").unwrap().to_str().unwrap()
    );
}

#[tokio::test]
async fn method_not_allowed_returns_envelope() {
    let (status, _, json) = request("DELETE", "/health", None, state_without_db()).await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    assert!(json["error"]["code"].is_string());
    assert!(json["error"]["requestId"].is_string());
}

#[tokio::test]
async fn ping_echoes_valid_json() {
    let (status, _, json) = request(
        "POST",
        "/api/v1/ping",
        Some(serde_json::json!({ "hello": "world" })),
        state_without_db(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["echo"]["hello"], "world");
}

#[tokio::test]
async fn ping_rejects_non_json_content_type() {
    let app = build_router(state_without_db());
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/ping")
        .header(header::CONTENT_TYPE, "text/plain")
        .body(Body::from("hello"))
        .unwrap();
    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(json["error"]["code"], "VALIDATION_ERROR");
}

#[tokio::test]
async fn ping_rejects_malformed_json() {
    let app = build_router(state_without_db());
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/ping")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from("{not json"))
        .unwrap();
    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(json["error"]["code"], "VALIDATION_ERROR");
}

#[tokio::test]
async fn ping_rejects_oversized_body() {
    let big = serde_json::json!({ "data": "x".repeat(2 * 1024 * 1024) });
    let (status, _, json) = request("POST", "/api/v1/ping", Some(big), state_without_db()).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(json["error"]["code"], "VALIDATION_ERROR");
}

#[tokio::test]
async fn cors_rejects_unlisted_origin() {
    let app = build_router(state_without_db());
    let req = Request::builder()
        .method("GET")
        .uri("/health")
        .header(header::ORIGIN, "https://evil.example.com")
        .body(Body::empty())
        .unwrap();
    let response = app.oneshot(req).await.unwrap();
    // Request still succeeds; CORS headers simply must not allow the origin.
    assert_eq!(response.status(), StatusCode::OK);
    assert!(response
        .headers()
        .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
        .is_none());
}

#[tokio::test]
async fn cors_allows_listed_origin() {
    let app = build_router(state_without_db());
    let req = Request::builder()
        .method("GET")
        .uri("/health")
        .header(header::ORIGIN, "http://localhost:3000")
        .body(Body::empty())
        .unwrap();
    let response = app.oneshot(req).await.unwrap();
    assert_eq!(
        response
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .unwrap(),
        "http://localhost:3000"
    );
}

#[tokio::test]
async fn security_headers_present_on_success_and_error() {
    for uri in ["/health", "/missing"] {
        let app = build_router(state_without_db());
        let req = Request::builder().uri(uri).body(Body::empty()).unwrap();
        let response = app.oneshot(req).await.unwrap();
        assert_eq!(
            response
                .headers()
                .get(header::X_CONTENT_TYPE_OPTIONS)
                .unwrap(),
            "nosniff",
            "missing nosniff on {uri}"
        );
        assert!(response.headers().contains_key(header::CACHE_CONTROL));
    }
}

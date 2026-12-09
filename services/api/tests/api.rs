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
        solana_rpc_url: None,
    }
}

fn state_without_db() -> AppState {
    AppState {
        config: test_config(),
        db: None,
        solana_rpc: None,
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
        solana_rpc: None,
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

/* ---------- Token identity (Task 3.1) ---------- */

/// Spins up a mock Solana JSON-RPC server on an ephemeral port returning the
/// given canned `result.value` (or a JSON-RPC error when `rpc_error` is set).
/// Returns the base URL to hand to `SolanaRpc::new`.
async fn mock_rpc_server(value: serde_json::Value) -> String {
    let app = axum::Router::new().route(
        "/",
        axum::routing::post(move || {
            let value = value.clone();
            async move {
                axum::Json(serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": 1,
                    "result": { "context": { "slot": 1 }, "value": value }
                }))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    format!("http://{addr}")
}

fn state_with_rpc(url: String) -> AppState {
    AppState {
        config: test_config(),
        db: None,
        solana_rpc: Some(swapwise_api::providers::solana_rpc::SolanaRpc::new(url)),
    }
}

const WSOL: &str = "So11111111111111111111111111111111111111112";

#[tokio::test]
async fn identity_rejects_invalid_mint_before_rpc() {
    // No RPC configured at all — validation must fire first.
    let (status, _, json) = request(
        "GET",
        "/api/v1/tokens/not-a-mint/identity",
        None,
        state_without_db(),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(json["error"]["code"], "VALIDATION_ERROR");
}

#[tokio::test]
async fn identity_without_rpc_config_returns_provider_unavailable() {
    let (status, _, json) = request(
        "GET",
        &format!("/api/v1/tokens/{WSOL}/identity"),
        None,
        state_without_db(),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert_eq!(json["error"]["code"], "PROVIDER_UNAVAILABLE");
}

#[tokio::test]
async fn identity_missing_account_is_structured_negative() {
    let url = mock_rpc_server(serde_json::Value::Null).await;
    let (status, _, json) = request(
        "GET",
        &format!("/api/v1/tokens/{WSOL}/identity"),
        None,
        state_with_rpc(url),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["classification"], "missing");
    assert_eq!(json["quality"], "verified");
    assert_eq!(json["source"], "solana-rpc");
    assert!(json["observedAt"].is_string());
}

#[tokio::test]
async fn identity_non_token_account() {
    let url = mock_rpc_server(serde_json::json!({
        "owner": "11111111111111111111111111111111",
        "lamports": 1000,
        "data": { "program": "system", "parsed": { "type": "account" } }
    }))
    .await;
    let (status, _, json) = request(
        "GET",
        &format!("/api/v1/tokens/{WSOL}/identity"),
        None,
        state_with_rpc(url),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["classification"], "not-a-token-mint");
    assert_eq!(json["tokenProgram"], serde_json::Value::Null);
}

#[tokio::test]
async fn identity_spl_token_mint() {
    let url = mock_rpc_server(serde_json::json!({
        "owner": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA",
        "lamports": 1461600,
        "data": {
            "program": "spl-token",
            "parsed": {
                "type": "mint",
                "info": {
                    "decimals": 9,
                    "supply": "1000000000000000",
                    "mintAuthority": "11111111111111111111111111111111",
                    "freezeAuthority": null,
                    "isInitialized": true
                }
            }
        }
    }))
    .await;
    let (status, _, json) = request(
        "GET",
        &format!("/api/v1/tokens/{WSOL}/identity"),
        None,
        state_with_rpc(url),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["classification"], "spl-token-mint");
    assert_eq!(json["tokenProgram"], "spl-token");
    assert_eq!(json["decimals"], 9);
    assert_eq!(json["supply"], "1000000000000000");
    assert_eq!(json["freezeAuthority"], serde_json::Value::Null);
    assert_eq!(json["isInitialized"], true);
    assert_eq!(json["quality"], "verified");
}

#[tokio::test]
async fn identity_token_2022_mint() {
    let url = mock_rpc_server(serde_json::json!({
        "owner": "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb",
        "lamports": 1461600,
        "data": {
            "program": "spl-token-2022",
            "parsed": {
                "type": "mint",
                "info": {
                    "decimals": 6,
                    "supply": "5000000000000",
                    "mintAuthority": null,
                    "freezeAuthority": "11111111111111111111111111111111",
                    "isInitialized": true
                }
            }
        }
    }))
    .await;
    let (status, _, json) = request(
        "GET",
        &format!("/api/v1/tokens/{WSOL}/identity"),
        None,
        state_with_rpc(url),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["classification"], "token-2022-mint");
    assert_eq!(json["tokenProgram"], "token-2022");
    assert_eq!(json["mintAuthority"], serde_json::Value::Null);
    assert_eq!(json["freezeAuthority"], "11111111111111111111111111111111");
}

/// Mock RPC returning a raw response (status + body) for error-path tests.
async fn mock_rpc_raw(status: u16, body: String) -> String {
    let app = axum::Router::new().route(
        "/",
        axum::routing::post(move || {
            let body = body.clone();
            async move {
                (
                    axum::http::StatusCode::from_u16(status).unwrap(),
                    [(axum::http::header::CONTENT_TYPE, "application/json")],
                    body,
                )
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    format!("http://{addr}")
}

#[tokio::test]
async fn identity_rpc_http_error_maps_to_provider_unavailable() {
    let url = mock_rpc_raw(500, "{}".to_string()).await;
    let (status, _, json) = request(
        "GET",
        &format!("/api/v1/tokens/{WSOL}/identity"),
        None,
        state_with_rpc(url),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert_eq!(json["error"]["code"], "PROVIDER_UNAVAILABLE");
    assert_eq!(json["error"]["retryable"], true);
}

#[tokio::test]
async fn identity_rpc_malformed_json_maps_to_invalid_response() {
    let url = mock_rpc_raw(200, "not json".to_string()).await;
    let (status, _, json) = request(
        "GET",
        &format!("/api/v1/tokens/{WSOL}/identity"),
        None,
        state_with_rpc(url),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(json["error"]["code"], "INVALID_PROVIDER_RESPONSE");
}

#[tokio::test]
async fn identity_rpc_error_object_maps_to_provider_unavailable() {
    let url = mock_rpc_raw(
        200,
        serde_json::json!({
            "jsonrpc": "2.0", "id": 1,
            "error": { "code": -32602, "message": "Invalid param: Invalid public key input" }
        })
        .to_string(),
    )
    .await;
    let (status, _, json) = request(
        "GET",
        &format!("/api/v1/tokens/{WSOL}/identity"),
        None,
        state_with_rpc(url),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert_eq!(json["error"]["code"], "PROVIDER_UNAVAILABLE");
}

#[tokio::test]
async fn identity_rpc_unexpected_shape_is_safe() {
    // Valid JSON-RPC envelope but result.value is an unexpected scalar.
    let url = mock_rpc_server(serde_json::json!("unexpected")).await;
    let (status, _, json) = request(
        "GET",
        &format!("/api/v1/tokens/{WSOL}/identity"),
        None,
        state_with_rpc(url),
    )
    .await;
    // Value exists but isn't an account object → not-a-token-mint, never a panic.
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["classification"], "not-a-token-mint");
}

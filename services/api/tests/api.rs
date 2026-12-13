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
        coingecko_demo_api_key: None,
        coingecko_base_url: "https://api.coingecko.com/api/v3".to_string(),
        supabase_url: None,
        supabase_jwt_secret: None,
        supabase_service_role_key: None,
        wallet_session_secret: Some("test-wallet-secret".to_string()),
        app_domain: "localhost:3000".to_string(),
    }
}

fn state_without_db() -> AppState {
    AppState {
        config: test_config(),
        db: None,
        solana_rpc: None,
        coingecko: None,
        http: reqwest::Client::new(),
        challenges: swapwise_api::auth::wallet::ChallengeStore::new(),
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
        coingecko: None,
        http: reqwest::Client::new(),
        challenges: swapwise_api::auth::wallet::ChallengeStore::new(),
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
        coingecko: None,
        http: reqwest::Client::new(),
        challenges: swapwise_api::auth::wallet::ChallengeStore::new(),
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
    let app = axum::Router::new().fallback(move || {
        let body = body.clone();
        async move {
            (
                axum::http::StatusCode::from_u16(status).unwrap(),
                [(axum::http::header::CONTENT_TYPE, "application/json")],
                body,
            )
        }
    });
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

/* ---------- Token search (Task 3.3) ---------- */

fn state_with_coingecko(url: String) -> AppState {
    AppState {
        config: test_config(),
        db: None,
        solana_rpc: None,
        coingecko: Some(swapwise_api::providers::coingecko::CoinGeckoClient::new(
            url, "test-key",
        )),
        http: reqwest::Client::new(),
        challenges: swapwise_api::auth::wallet::ChallengeStore::new(),
    }
}

const CG_BODY: &str = r#"{
  "data": [{
    "type": "pool", "id": "p1",
    "attributes": { "address": "PoolAddr1111111111111111111111111111111", "liquidity_usd": 1000.0 },
    "relationships": {
      "base_token": { "data": { "type": "token", "id": "t1" } },
      "dex": { "data": { "type": "dex", "id": "d1" } }
    }
  }],
  "included": [
    { "type": "token", "id": "t1", "attributes": { "name": "Wrapped SOL", "symbol": "SOL",
      "address": "So11111111111111111111111111111111111111112" } },
    { "type": "dex", "id": "d1", "attributes": { "name": "Raydium" } }
  ]
}"#;

#[tokio::test]
async fn search_requires_query() {
    let (status, _, json) = request("GET", "/api/v1/tokens/search", None, state_without_db()).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(json["error"]["code"], "VALIDATION_ERROR");
}

#[tokio::test]
async fn search_unconfigured_returns_provider_unavailable() {
    let (status, _, json) = request(
        "GET",
        "/api/v1/tokens/search?q=sol",
        None,
        state_without_db(),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert_eq!(json["error"]["code"], "PROVIDER_UNAVAILABLE");
}

#[tokio::test]
async fn search_returns_normalized_candidates() {
    let url = mock_rpc_raw(200, CG_BODY.to_string()).await;
    let (status, _, json) = request(
        "GET",
        "/api/v1/tokens/search?q=wrapped%20sol",
        None,
        state_with_coingecko(url),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["resultCount"], 1);
    assert_eq!(
        json["results"][0]["mint"],
        "So11111111111111111111111111111111111111112"
    );
    assert_eq!(json["results"][0]["symbol"], "SOL");
    assert_eq!(json["results"][0]["network"], "solana");
    assert_eq!(json["results"][0]["quality"], "estimated");
    assert_eq!(json["results"][0]["pools"][0]["dexId"], "Raydium");
    assert_eq!(json["results"][0]["pools"][0]["liquidityUsd"], 1000.0);
    assert!(json["observedAt"].is_string());
}

#[tokio::test]
async fn search_empty_results_is_200() {
    let url = mock_rpc_raw(200, r#"{"data": []}"#.to_string()).await;
    let (status, _, json) = request(
        "GET",
        "/api/v1/tokens/search?q=zzz",
        None,
        state_with_coingecko(url),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["resultCount"], 0);
    assert_eq!(json["results"].as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn search_rate_limited_maps_to_429_code() {
    let url = mock_rpc_raw(429, "{}".to_string()).await;
    let (status, _, json) = request(
        "GET",
        "/api/v1/tokens/search?q=sol",
        None,
        state_with_coingecko(url),
    )
    .await;
    assert_eq!(json["error"]["code"], "PROVIDER_RATE_LIMITED");
    assert!(status.is_client_error() || status.is_server_error());
}

#[tokio::test]
async fn search_malformed_provider_body_is_invalid_response() {
    let url = mock_rpc_raw(200, "garbage".to_string()).await;
    let (status, _, json) = request(
        "GET",
        "/api/v1/tokens/search?q=sol",
        None,
        state_with_coingecko(url),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(json["error"]["code"], "INVALID_PROVIDER_RESPONSE");
}

/* ---------- Token pools (Task 3.4) ---------- */

const CG_POOLS_BODY: &str = r#"{
  "data": [
    { "type": "pool", "id": "p1", "attributes": { "address": "PoolA111111111111111111111111111111111", "reserve_in_usd": 250000.0, "name": "Deep" },
      "relationships": { "dex": { "data": { "type": "dex", "id": "d1" } } } },
    { "type": "pool", "id": "p2", "attributes": { "address": "PoolB222222222222222222222222222222222" },
      "relationships": { "dex": { "data": { "type": "dex", "id": "d2" } } } }
  ],
  "included": [
    { "type": "dex", "id": "d1", "attributes": { "name": "Orca" } },
    { "type": "dex", "id": "d2", "attributes": { "name": "Raydium" } }
  ]
}"#;

#[tokio::test]
async fn pools_sorted_with_liquidity_default() {
    let url = mock_rpc_raw(200, CG_POOLS_BODY.to_string()).await;
    let (status, _, json) = request(
        "GET",
        &format!("/api/v1/tokens/{WSOL}/pools"),
        None,
        state_with_coingecko(url),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        json["defaultPoolAddress"],
        "PoolA111111111111111111111111111111111"
    );
    assert_eq!(json["pools"][0]["liquidityUsd"], 250000.0);
    assert_eq!(json["pools"][0]["dexId"], "Orca");
    assert_eq!(json["source"], "coingecko");
}

#[tokio::test]
async fn pools_all_null_liquidity_has_no_default() {
    let url = mock_rpc_raw(
        200,
        r#"{"data":[{"type":"pool","id":"p","attributes":{"address":"PoolX111111111111111111111111111111111"},"relationships":{}}]}"#
            .to_string(),
    )
    .await;
    let (status, _, json) = request(
        "GET",
        &format!("/api/v1/tokens/{WSOL}/pools"),
        None,
        state_with_coingecko(url),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["defaultPoolAddress"], serde_json::Value::Null);
}

#[tokio::test]
async fn pools_invalid_mint_rejected() {
    let (status, _, json) = request(
        "GET",
        "/api/v1/tokens/bad-mint/pools",
        None,
        state_without_db(),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(json["error"]["code"], "VALIDATION_ERROR");
}

/* ---------- M4 endpoints ---------- */

#[tokio::test]
async fn market_returns_normalized_fields() {
    let url = mock_rpc_raw(
        200,
        r#"{"data":{"attributes":{"price":12.5,"market_cap_usd":1000000,"fdv_usd":2000000,"volume_usd":5000}}}"#.to_string(),
    )
    .await;
    // market endpoint calls token_market AND token_pools — mock returns same body for both;
    // pools body lacks `data` array of pools but normalize_pools errors → liquidity skipped gracefully?
    // Actually normalize_pools_response on this body: data is object not array → Err → liquidity block skipped via if let Ok? No — token_pools returns Err, caught by `if let Ok(pools)` → skipped. Good.
    let (status, _, json) = request(
        "GET",
        &format!("/api/v1/tokens/{WSOL}/market"),
        None,
        state_with_coingecko(url),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["priceUsd"], 12.5);
    assert_eq!(json["marketCapUsd"], 1000000.0);
    assert_eq!(json["fdvUsd"], 2000000.0);
    assert_eq!(json["volume24hUsd"], 5000.0);
}

#[tokio::test]
async fn ohlcv_validates_and_normalizes() {
    let url = mock_rpc_raw(
        200,
        r#"{"data":[{"timestamp":200,"open":2,"high":3,"low":1,"close":2.5},{"timestamp":100,"open":1,"high":1.2,"low":0.9,"close":1.1}]}"#.to_string(),
    )
    .await;
    let pool = "So11111111111111111111111111111111111111112";
    let (status, _, json) = request(
        "GET",
        &format!("/api/v1/tokens/{WSOL}/pools/{pool}/ohlcv?range=1d"),
        None,
        state_with_coingecko(url),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["candles"].as_array().unwrap().len(), 2);
    assert_eq!(json["candles"][0]["t"], 100); // sorted asc
    assert_eq!(json["granularity"], "hour");
}

#[tokio::test]
async fn ohlcv_bad_range_rejected() {
    let (status, _, _json) = request(
        "GET",
        &format!("/api/v1/tokens/{WSOL}/pools/{WSOL}/ohlcv?range=99y"),
        None,
        state_without_db(),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn trades_unknown_side_stays_null() {
    let url = mock_rpc_raw(
        200,
        r#"{"data":[{"kind":"buy","price_usd":1.5},{"type":"weird","price_usd":1.6}]}"#.to_string(),
    )
    .await;
    let (status, _, json) = request(
        "GET",
        &format!("/api/v1/tokens/{WSOL}/pools/{WSOL}/trades"),
        None,
        state_with_coingecko(url),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["trades"][0]["side"], "buy");
    assert_eq!(json["trades"][1]["side"], serde_json::Value::Null);
}

#[tokio::test]
async fn risk_returns_evidence_without_score() {
    // No RPC configured → authorities Unknown, holders unavailable, but 200.
    let url = mock_rpc_raw(
        200,
        r#"{"data":[{"type":"pool","id":"p","attributes":{"address":"PoolA111111111111111111111111111111111","reserve_in_usd":1000.0},"relationships":{}}]}"#.to_string(),
    )
    .await;
    let (status, _, json) = request(
        "GET",
        &format!("/api/v1/tokens/{WSOL}/risk"),
        None,
        state_with_coingecko(url),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["mintAuthorityStatus"], "unknown");
    assert_eq!(json["holderConcentration"]["status"], "unavailable");
    assert_eq!(json["reportedLiquidityAcrossReturnedPoolsUsd"], 1000.0);
    assert!(json.get("score").is_none() && json.get("safetyScore").is_none());
}

/* ---------- Auth (Milestone: Supabase + wallet) ---------- */

const TEST_WALLET: &str = "So11111111111111111111111111111111111111112";

#[tokio::test]
async fn wallet_challenge_returns_nonce_and_message() {
    let (status, _, json) = request(
        "POST",
        "/api/v1/auth/wallet/challenge",
        Some(serde_json::json!({ "address": TEST_WALLET })),
        state_without_db(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(json["nonce"].as_str().unwrap().len() >= 16);
    let msg = json["message"].as_str().unwrap();
    assert!(msg.contains(&format!("wallet:{TEST_WALLET}")));
    assert!(msg.contains("domain:localhost:3000"));
    assert!(msg.contains("nonce:"));
}

#[tokio::test]
async fn wallet_challenge_rejects_invalid_address() {
    let (status, _, json) = request(
        "POST",
        "/api/v1/auth/wallet/challenge",
        Some(serde_json::json!({ "address": "not-an-address" })),
        state_without_db(),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(json["error"]["code"], "VALIDATION_ERROR");
}

#[tokio::test]
async fn wallet_verify_rejects_unknown_nonce() {
    let (status, _, json) = request(
        "POST",
        "/api/v1/auth/wallet/verify",
        Some(serde_json::json!({
            "address": TEST_WALLET,
            "nonce": "deadbeefdeadbeefdeadbeefdeadbeef",
            "signature": "sig"
        })),
        state_without_db(),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(json["error"]["code"], "VALIDATION_ERROR");
}

#[tokio::test]
async fn me_requires_auth() {
    let (status, _, json) = request("GET", "/api/v1/me", None, state_without_db()).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(json["error"]["code"], "UNAUTHORIZED");
}

#[tokio::test]
async fn watchlist_requires_auth() {
    let (status, _, json) = request("GET", "/api/v1/watchlist", None, state_without_db()).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(json["error"]["code"], "UNAUTHORIZED");
}

#[tokio::test]
async fn me_rejects_garbage_bearer_token() {
    let app = build_router(state_without_db());
    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/me")
        .header(header::AUTHORIZATION, "Bearer garbage.token.here")
        .body(Body::empty())
        .unwrap();
    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn wallet_session_token_accepted_by_middleware() {
    // Craft a valid wallet-session JWT (HS256, iss=swapwise-wallet).
    let now = time::OffsetDateTime::now_utc().unix_timestamp() as usize;
    let claims = serde_json::json!({
        "sub": "wallet:So11111111111111111111111111111111111111112",
        "wallet": "So11111111111111111111111111111111111111112",
        "iss": "swapwise-wallet",
        "iat": now,
        "exp": now + 3600
    });
    let token = jsonwebtoken::encode(
        &jsonwebtoken::Header::new(jsonwebtoken::Algorithm::HS256),
        &claims,
        &jsonwebtoken::EncodingKey::from_secret(b"test-wallet-secret"),
    )
    .unwrap();
    let app = build_router(state_without_db());
    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/me")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();
    let res = app.oneshot(req).await.unwrap();
    // Token is valid → passes auth, fails later at DB lookup (no DB in test).
    assert_ne!(res.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn expired_wallet_token_rejected() {
    let now = time::OffsetDateTime::now_utc().unix_timestamp() as usize;
    let claims = serde_json::json!({
        "sub": "wallet:x", "wallet": "x", "iss": "swapwise-wallet",
        "iat": now - 7200, "exp": now - 3600
    });
    let token = jsonwebtoken::encode(
        &jsonwebtoken::Header::new(jsonwebtoken::Algorithm::HS256),
        &claims,
        &jsonwebtoken::EncodingKey::from_secret(b"test-wallet-secret"),
    )
    .unwrap();
    let (status, _, _) = {
        let app = build_router(state_without_db());
        let req = Request::builder()
            .method("GET")
            .uri("/api/v1/me")
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .body(Body::empty())
            .unwrap();
        let res = app.oneshot(req).await.unwrap();
        (res.status(), (), ())
    };
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn wallet_token_wrong_issuer_rejected() {
    let now = time::OffsetDateTime::now_utc().unix_timestamp() as usize;
    let claims = serde_json::json!({
        "sub": "x", "wallet": "x", "iss": "evil-issuer",
        "iat": now, "exp": now + 3600
    });
    let token = jsonwebtoken::encode(
        &jsonwebtoken::Header::new(jsonwebtoken::Algorithm::HS256),
        &claims,
        &jsonwebtoken::EncodingKey::from_secret(b"test-wallet-secret"),
    )
    .unwrap();
    let app = build_router(state_without_db());
    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/me")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();
    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
}

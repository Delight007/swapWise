pub mod auth;
pub mod tokens;
pub mod watchlist;

use axum::routing::{get, post};
use axum::Router;
use serde_json::{json, Value};

use crate::errors::ApiResult;
use crate::extractors::api_json::ApiJson;
use crate::state::AppState;

/// `/api/v1` route aggregator. Resource routers are merged here as features
/// land (tokens, investigations, quotes, me, realtime — docs/08).
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/ping", post(ping))
        .route("/health", get(api_health))
        .merge(tokens::router())
        .merge(auth::router())
        .merge(watchlist::router())
}

/// Minimal smoke endpoint used to exercise the request pipeline
/// (validation extractor, error envelope, request ID) end to end.
async fn ping(ApiJson(body): ApiJson<Value>) -> ApiResult<axum::Json<Value>> {
    Ok(axum::Json(json!({ "echo": body, "timestamp": utc_now() })))
}

async fn api_health() -> ApiResult<axum::Json<Value>> {
    Ok(axum::Json(json!({ "status": "ok", "namespace": "v1" })))
}

fn utc_now() -> String {
    time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_default()
}

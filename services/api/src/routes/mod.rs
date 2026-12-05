use axum::response::Json;
use axum::routing::get;
use axum::Router;

use crate::errors::ApiResult;

pub fn router() -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/ready", get(readiness))
}

async fn health() -> ApiResult<Json<serde_json::Value>> {
    Ok(Json(serde_json::json!({
        "status": "ok",
        "service": "swapwise-api",
        "timestamp": utc_now_rfc3339(),
    })))
}

async fn readiness() -> ApiResult<Json<serde_json::Value>> {
    // Database readiness check is added when persistence lands (Phase 1.2+).
    // Until then report the API process itself as ready.
    Ok(Json(serde_json::json!({
        "status": "ready",
        "checks": { "api": "ok", "database": "skipped" },
        "timestamp": utc_now_rfc3339(),
    })))
}

fn utc_now_rfc3339() -> String {
    time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_default()
}

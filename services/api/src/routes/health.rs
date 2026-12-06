use axum::routing::get;
use axum::Router;

use crate::errors::ApiResult;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/health", get(health))
        .route("/ready", get(readiness))
}

async fn health() -> ApiResult<axum::Json<serde_json::Value>> {
    Ok(axum::Json(serde_json::json!({
        "status": "ok",
        "service": "swapwise-api",
        "version": env!("CARGO_PKG_VERSION"),
        "timestamp": utc_now_rfc3339(),
    })))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
enum DbCheck {
    Ok,
    Skipped,
    Unavailable,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct ReadinessBody {
    status: &'static str,
    checks: Checks,
    timestamp: String,
}

#[derive(serde::Serialize)]
struct Checks {
    api: &'static str,
    database: DbCheck,
}

async fn readiness(state: axum::extract::State<AppState>) -> axum::response::Response {
    use axum::http::StatusCode;
    use axum::response::IntoResponse;

    let database = match &state.db {
        None => DbCheck::Skipped,
        Some(pool) => {
            match tokio::time::timeout(std::time::Duration::from_secs(5), crate::db::ping(pool))
                .await
            {
                Ok(Ok(())) => DbCheck::Ok,
                _ => DbCheck::Unavailable,
            }
        }
    };

    let ready = database != DbCheck::Unavailable;
    let body = ReadinessBody {
        status: if ready { "ready" } else { "degraded" },
        checks: Checks {
            api: "ok",
            database,
        },
        timestamp: utc_now_rfc3339(),
    };

    let status = if ready {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (status, axum::Json(body)).into_response()
}

fn utc_now_rfc3339() -> String {
    time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_default()
}

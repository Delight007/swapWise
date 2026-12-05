use sqlx::PgPool;

use crate::config::AppConfig;

/// Shared application state injected into Axum handlers.
#[derive(Clone)]
pub struct AppState {
    pub config: AppConfig,
    /// `None` when DATABASE_URL is not configured (development only —
    /// production startup fails earlier without it).
    pub db: Option<PgPool>,
}

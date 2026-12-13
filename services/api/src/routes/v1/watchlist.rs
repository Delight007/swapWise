//! Watchlist routes — authenticated CRUD backed by `watchlists` /
//! `watchlist_items`. Ownership enforced by `user_id` from the verified
//! JWT, never from client input.

use axum::extract::{Path, State};
use axum::routing::{delete, get};
use axum::Router;
use serde_json::json;
use sqlx::Row;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::auth::AuthExtractor;
use crate::dto::auth::{AddWatchlistItemRequest, WatchlistDto, WatchlistItemDto};
use crate::errors::{ApiResult, AppError};
use crate::extractors::api_json::ApiJson;
use crate::state::AppState;
use crate::utils::validation::is_solana_address;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/watchlist", get(list_watchlist).post(add_item))
        .route("/watchlist/items/{id}", delete(remove_item))
}

fn db(state: &AppState) -> ApiResult<&sqlx::PgPool> {
    state
        .db
        .as_ref()
        .ok_or_else(|| AppError::Database(anyhow::anyhow!("Database is not configured.")))
}

fn uid(user_id: &str) -> ApiResult<Uuid> {
    Uuid::parse_str(user_id).map_err(|_| AppError::Unauthorized)
}

/// GET /watchlist — default watchlist with items.
async fn list_watchlist(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
) -> ApiResult<axum::Json<serde_json::Value>> {
    let pool = db(&state)?;
    let user_id = uid(&user.user_id)?;

    // Ensure a default watchlist exists.
    sqlx::query(
        "insert into public.watchlists (user_id, name) values ($1, 'default')
         on conflict (user_id, name) do nothing",
    )
    .bind(user_id)
    .execute(pool)
    .await
    .map_err(|e| AppError::Database(anyhow::anyhow!("db: {e}")))?;

    let wl = sqlx::query(
        "select id, name from public.watchlists where user_id = $1 and name = 'default'",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::Database(anyhow::anyhow!("db: {e}")))?;
    let watchlist_id: Uuid = wl.get("id");

    let items = sqlx::query(
        "select id, mint, note, added_at from public.watchlist_items
         where watchlist_id = $1 order by added_at desc",
    )
    .bind(watchlist_id)
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::Database(anyhow::anyhow!("db: {e}")))?;

    let dto = WatchlistDto {
        id: watchlist_id.to_string(),
        name: "default".to_string(),
        items: items
            .iter()
            .map(|r| WatchlistItemDto {
                id: r.get::<Uuid, _>("id").to_string(),
                mint: r.get("mint"),
                note: r.get("note"),
                added_at: r
                    .get::<OffsetDateTime, _>("added_at")
                    .format(&Rfc3339)
                    .unwrap_or_default(),
            })
            .collect(),
    };
    Ok(axum::Json(json!(dto)))
}

/// POST /watchlist {mint, note?} — add item to default watchlist.
async fn add_item(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiJson(body): ApiJson<AddWatchlistItemRequest>,
) -> ApiResult<axum::Json<serde_json::Value>> {
    if !is_solana_address(&body.mint) {
        return Err(AppError::Validation(
            "mint must be a valid Solana address.".into(),
        ));
    }
    let pool = db(&state)?;
    let user_id = uid(&user.user_id)?;

    sqlx::query(
        "insert into public.watchlists (user_id, name) values ($1, 'default')
         on conflict (user_id, name) do nothing",
    )
    .bind(user_id)
    .execute(pool)
    .await
    .map_err(|e| AppError::Database(anyhow::anyhow!("db: {e}")))?;

    let wl =
        sqlx::query("select id from public.watchlists where user_id = $1 and name = 'default'")
            .bind(user_id)
            .fetch_one(pool)
            .await
            .map_err(|e| AppError::Database(anyhow::anyhow!("db: {e}")))?;
    let watchlist_id: Uuid = wl.get("id");

    let item = sqlx::query(
        "insert into public.watchlist_items (watchlist_id, mint, note)
         values ($1, $2, $3)
         on conflict (watchlist_id, mint) do update set note = excluded.note
         returning id, mint, note, added_at",
    )
    .bind(watchlist_id)
    .bind(&body.mint)
    .bind(&body.note)
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::Database(anyhow::anyhow!("db: {e}")))?;

    Ok(axum::Json(json!(WatchlistItemDto {
        id: item.get::<Uuid, _>("id").to_string(),
        mint: item.get("mint"),
        note: item.get("note"),
        added_at: item
            .get::<OffsetDateTime, _>("added_at")
            .format(&Rfc3339)
            .unwrap_or_default(),
    })))
}

/// DELETE /watchlist/items/{id} — remove item (ownership via watchlist join).
async fn remove_item(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    Path(id): Path<Uuid>,
) -> ApiResult<axum::Json<serde_json::Value>> {
    let pool = db(&state)?;
    let user_id = uid(&user.user_id)?;
    let res = sqlx::query(
        "delete from public.watchlist_items i
         using public.watchlists w
         where i.id = $1 and i.watchlist_id = w.id and w.user_id = $2",
    )
    .bind(id)
    .bind(user_id)
    .execute(pool)
    .await
    .map_err(|e| AppError::Database(anyhow::anyhow!("db: {e}")))?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("Item not found.".into()));
    }
    Ok(axum::Json(json!({ "deleted": true })))
}

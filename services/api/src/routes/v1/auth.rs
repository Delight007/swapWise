//! Auth routes: wallet challenge/verify, `/me`, wallet link/unlink.
//!
//! Email/password + Google OAuth are handled client-side by Supabase Auth;
//! the Rust API only verifies the resulting JWTs and manages wallet
//! identities + account data.

use axum::extract::State;
use axum::routing::{get, post};
use axum::Router;
use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use serde::Serialize;
use serde_json::json;
use sqlx::Row;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

use crate::auth::wallet::{validate_wallet_address, verify_signature};
use crate::auth::AuthExtractor;
use crate::dto::auth::*;
use crate::errors::{ApiResult, AppError};
use crate::extractors::api_json::ApiJson;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/auth/wallet/challenge", post(wallet_challenge))
        .route("/auth/wallet/verify", post(wallet_verify))
        .route("/me", get(me))
        .route("/me/wallets", post(link_wallet))
        .route("/me/wallets/unlink", post(unlink_wallet))
}

fn require_wallet_auth(state: &AppState) -> ApiResult<()> {
    if state.config.wallet_session_secret.is_none() {
        return Err(AppError::ProviderUnavailable(
            "Wallet authentication is not configured.".into(),
        ));
    }
    Ok(())
}

async fn wallet_challenge(
    State(state): State<AppState>,
    ApiJson(body): ApiJson<WalletChallengeRequest>,
) -> ApiResult<axum::Json<WalletChallengeResponse>> {
    require_wallet_auth(&state)?;
    validate_wallet_address(&body.address)?;
    state.challenges.sweep();
    let ch = state
        .challenges
        .issue(&body.address, &state.config.app_domain);
    Ok(axum::Json(WalletChallengeResponse {
        nonce: ch.nonce,
        message: ch.message,
        expires_at: rfc3339(ch.expires_at),
    }))
}

#[derive(Serialize)]
struct WalletSessionClaims {
    sub: String,
    wallet: String,
    iss: &'static str,
    exp: usize,
    iat: usize,
}

fn issue_wallet_token(state: &AppState, user_id: &str, wallet: &str) -> ApiResult<(String, u64)> {
    let secret = state
        .config
        .wallet_session_secret
        .as_ref()
        .ok_or_else(|| AppError::ProviderUnavailable("Wallet auth not configured.".into()))?;
    let now = OffsetDateTime::now_utc().unix_timestamp() as usize;
    let exp = now + 24 * 3600; // 24h — short-lived; wallet re-signs to refresh
    let claims = WalletSessionClaims {
        sub: user_id.to_string(),
        wallet: wallet.to_string(),
        iss: "swapwise-wallet",
        exp,
        iat: now,
    };
    let token = encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|_| AppError::Internal(anyhow::anyhow!("Failed to issue session.")))?;
    Ok((token, exp as u64))
}

/// Look up the auth.users.id linked to a wallet address, if any.
async fn user_id_for_wallet(state: &AppState, address: &str) -> ApiResult<Option<String>> {
    // No DB → treat every wallet as unlinked (wallet-only session still works).
    let Some(db) = state.db.as_ref() else {
        return Ok(None);
    };
    let row = sqlx::query("select user_id from public.user_wallets where address = $1")
        .bind(address)
        .fetch_optional(db)
        .await
        .map_err(|e| AppError::Database(anyhow::anyhow!("db: {e}")))?;
    Ok(row.map(|r| r.get::<uuid::Uuid, _>("user_id").to_string()))
}

async fn wallet_verify(
    State(state): State<AppState>,
    ApiJson(body): ApiJson<WalletVerifyRequest>,
) -> ApiResult<axum::Json<WalletVerifyResponse>> {
    require_wallet_auth(&state)?;
    validate_wallet_address(&body.address)?;

    // Consume the challenge first — single-use, expiry enforced.
    let ch = state.challenges.consume(&body.nonce)?;
    if ch.address != body.address {
        return Err(AppError::Validation("Challenge address mismatch.".into()));
    }
    // The client must sign the exact `message` returned by the challenge
    // endpoint — the stored challenge is authoritative.
    verify_signature(&body.address, &ch.message, &body.signature)?;

    // Linked wallet → session for that account. Unlinked wallet →
    // wallet-only session (user_id null) until linked via /me/wallets.
    let linked_user = user_id_for_wallet(&state, &body.address).await?;
    let session_sub = linked_user
        .clone()
        .unwrap_or_else(|| format!("wallet:{}", body.address));
    let (token, exp) = issue_wallet_token(&state, &session_sub, &body.address)?;

    Ok(axum::Json(WalletVerifyResponse {
        access_token: token,
        token_type: "Bearer",
        expires_at: rfc3339(exp),
        wallet_address: body.address,
        user_id: linked_user,
    }))
}

async fn me(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
) -> ApiResult<axum::Json<MeResponse>> {
    let db = state
        .db
        .as_ref()
        .ok_or_else(|| AppError::Database(anyhow::anyhow!("Database is not configured.")))?;

    let profile =
        sqlx::query("select username, display_name, avatar_url from public.profiles where id = $1")
            .bind(uuid::Uuid::parse_str(&user.user_id).ok())
            .fetch_optional(db)
            .await
            .map_err(|e| AppError::Database(anyhow::anyhow!("db: {e}")))?
            .map(|r| ProfileDto {
                username: r.get("username"),
                display_name: r.get("display_name"),
                avatar_url: r.get("avatar_url"),
            });

    let wallet_rows = sqlx::query(
        "select address, is_primary, verified_at from public.user_wallets where user_id = $1 order by is_primary desc, created_at",
    )
    .bind(uuid::Uuid::parse_str(&user.user_id).ok())
    .fetch_all(db)
    .await
    .map_err(|e| AppError::Database(anyhow::anyhow!("db: {e}")))?;
    let wallets = wallet_rows
        .iter()
        .map(|r| WalletDto {
            address: r.get("address"),
            is_primary: r.get("is_primary"),
            verified_at: r
                .get::<time::OffsetDateTime, _>("verified_at")
                .format(&Rfc3339)
                .unwrap_or_default(),
        })
        .collect();

    Ok(axum::Json(MeResponse {
        user_id: user.user_id,
        wallet_address: user.wallet_address,
        wallet_session: user.wallet_session,
        profile,
        wallets,
    }))
}

async fn link_wallet(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiJson(body): ApiJson<LinkWalletRequest>,
) -> ApiResult<axum::Json<serde_json::Value>> {
    require_wallet_auth(&state)?;
    let uid = uuid::Uuid::parse_str(&user.user_id)
        .map_err(|_| AppError::Validation("Wallet-only sessions cannot link wallets.".into()))?;
    let db = state
        .db
        .as_ref()
        .ok_or_else(|| AppError::Database(anyhow::anyhow!("Database is not configured.")))?;

    validate_wallet_address(&body.address)?;
    let ch = state.challenges.consume(&body.nonce)?;
    if ch.address != body.address {
        return Err(AppError::Validation("Challenge address mismatch.".into()));
    }
    verify_signature(&body.address, &ch.message, &body.signature)?;

    // Ensure the wallet isn't already linked to another account.
    let existing = sqlx::query("select user_id from public.user_wallets where address = $1")
        .bind(&body.address)
        .fetch_optional(db)
        .await
        .map_err(|e| AppError::Database(anyhow::anyhow!("db: {e}")))?;
    if let Some(row) = existing {
        let owner: uuid::Uuid = row.get("user_id");
        if owner != uid {
            return Err(AppError::Validation(
                "Wallet is already linked to another account.".into(),
            ));
        }
    } else {
        sqlx::query(
            "insert into public.user_wallets (user_id, address, is_primary)
             values ($1, $2, not exists (select 1 from public.user_wallets where user_id = $1))",
        )
        .bind(uid)
        .bind(&body.address)
        .execute(db)
        .await
        .map_err(|e| AppError::Database(anyhow::anyhow!("db: {e}")))?;
    }

    Ok(axum::Json(
        json!({ "linked": true, "address": body.address }),
    ))
}

/// Unlink a wallet — requires a fresh signature challenge, same as linking.
async fn unlink_wallet(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiJson(body): ApiJson<UnlinkWalletRequest>,
) -> ApiResult<axum::Json<serde_json::Value>> {
    require_wallet_auth(&state)?;
    let uid = uuid::Uuid::parse_str(&user.user_id).map_err(|_| AppError::Forbidden)?;
    let db = state
        .db
        .as_ref()
        .ok_or_else(|| AppError::Database(anyhow::anyhow!("Database is not configured.")))?;

    validate_wallet_address(&body.address)?;
    let ch = state.challenges.consume(&body.nonce)?;
    if ch.address != body.address {
        return Err(AppError::Validation("Challenge address mismatch.".into()));
    }
    verify_signature(&body.address, &ch.message, &body.signature)?;

    let res = sqlx::query("delete from public.user_wallets where user_id = $1 and address = $2")
        .bind(uid)
        .bind(&body.address)
        .execute(db)
        .await
        .map_err(|e| AppError::Database(anyhow::anyhow!("db: {e}")))?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("Wallet not found.".into()));
    }
    Ok(axum::Json(json!({ "unlinked": true })))
}

fn rfc3339(unix_secs: u64) -> String {
    OffsetDateTime::from_unix_timestamp(unix_secs as i64)
        .ok()
        .and_then(|t| t.format(&Rfc3339).ok())
        .unwrap_or_default()
}

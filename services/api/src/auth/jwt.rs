//! JWT verification for Supabase access tokens and SwapWise wallet sessions.
//!
//! Supabase tokens are verified via JWKS (ES256) fetched once from
//! `{SUPABASE_URL}/auth/v1/.well-known/jwks.json`, or via the legacy
//! `SUPABASE_JWT_SECRET` (HS256) when configured. Wallet sessions are
//! SwapWise-issued HS256 JWTs (`iss: swapwise-wallet`) verified with
//! `WALLET_SESSION_SECRET`.

use axum::extract::{FromRef, FromRequestParts};
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use axum::http::HeaderMap;
use jsonwebtoken::{decode, Algorithm, DecodingKey, Validation};
use serde::Deserialize;
use tokio::sync::OnceCell;

use crate::errors::{ApiResult, AppError};
use crate::state::AppState;

/// Authenticated principal resolved from a Bearer token.
#[derive(Debug, Clone)]
pub struct AuthUser {
    /// `auth.users.id` for Supabase sessions; `wallet:<address>` for
    /// wallet-only sessions that have not been linked to an account.
    pub user_id: String,
    /// Linked Solana wallet address when the session is wallet-backed.
    pub wallet_address: Option<String>,
    /// `true` when the token was issued by SwapWise (wallet session).
    pub wallet_session: bool,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct SupabaseClaims {
    sub: String,
    exp: usize,
    #[serde(default)]
    email: Option<String>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct WalletClaims {
    sub: String,
    exp: usize,
    wallet: String,
}

static JWKS: OnceCell<jsonwebtoken::jwk::JwkSet> = OnceCell::const_new();

async fn get_jwks(state: &AppState) -> ApiResult<jsonwebtoken::jwk::JwkSet> {
    let url = state
        .config
        .supabase_url
        .as_deref()
        .map(|u| format!("{u}/auth/v1/.well-known/jwks.json"))
        .ok_or_else(|| AppError::ProviderUnavailable("Supabase is not configured.".into()))?;
    if let Some(jwks) = JWKS.get() {
        return Ok(jwks.clone());
    }
    let resp = state
        .providers_http()
        .get(&url)
        .send()
        .await
        .map_err(|_| AppError::ProviderUnavailable("Could not reach Supabase JWKS.".into()))?;
    if !resp.status().is_success() {
        return Err(AppError::ProviderUnavailable(
            "Supabase JWKS fetch failed.".into(),
        ));
    }
    let jwks: jsonwebtoken::jwk::JwkSet = resp
        .json()
        .await
        .map_err(|_| AppError::InvalidProviderResponse("Malformed JWKS response.".into()))?;
    let _ = JWKS.set(jwks.clone());
    Ok(jwks)
}

/// Extract and verify the Bearer token. Tries the wallet-session secret
/// first (issuer `swapwise-wallet`), then Supabase JWT verification.
pub async fn authenticate(headers: &HeaderMap, state: &AppState) -> ApiResult<AuthUser> {
    let token = headers
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or_else(|| AppError::Unauthorized)?
        .trim()
        .to_string();
    if token.is_empty() {
        return Err(AppError::Unauthorized);
    }

    // 1) Wallet session JWT (HS256, our secret).
    if let Some(secret) = &state.config.wallet_session_secret {
        let mut val = Validation::new(Algorithm::HS256);
        val.set_issuer(&["swapwise-wallet"]);
        if let Ok(data) =
            decode::<WalletClaims>(&token, &DecodingKey::from_secret(secret.as_bytes()), &val)
        {
            return Ok(AuthUser {
                user_id: data.claims.sub,
                wallet_address: Some(data.claims.wallet),
                wallet_session: true,
            });
        }
    }

    // 2) Supabase JWT — ES256 via JWKS, or HS256 via JWT secret.
    if let Some(secret) = &state.config.supabase_jwt_secret {
        let mut val = Validation::new(Algorithm::HS256);
        val.validate_aud = false;
        let data =
            decode::<SupabaseClaims>(&token, &DecodingKey::from_secret(secret.as_bytes()), &val)
                .map_err(|_| AppError::Unauthorized)?;
        return Ok(AuthUser {
            user_id: data.claims.sub,
            wallet_address: None,
            wallet_session: false,
        });
    }

    if state.config.supabase_url.is_some() {
        let jwks = get_jwks(state).await?;
        let header = jsonwebtoken::decode_header(&token).map_err(|_| AppError::Unauthorized)?;
        let kid = header.kid.ok_or_else(|| AppError::Unauthorized)?;
        let jwk = jwks.find(&kid).ok_or_else(|| AppError::Unauthorized)?;
        let key = DecodingKey::from_jwk(jwk).map_err(|_| AppError::Unauthorized)?;
        let mut val = Validation::new(Algorithm::ES256);
        val.validate_aud = false;
        let data =
            decode::<SupabaseClaims>(&token, &key, &val).map_err(|_| AppError::Unauthorized)?;
        return Ok(AuthUser {
            user_id: data.claims.sub,
            wallet_address: None,
            wallet_session: false,
        });
    }

    Err(AppError::Unauthorized)
}

/// Axum extractor — resolves `AuthUser` from the `Authorization` header.
pub struct AuthExtractor(pub AuthUser);

impl<S> FromRequestParts<S> for AuthExtractor
where
    S: Send + Sync,
    AppState: axum::extract::FromRef<S>,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let app_state = AppState::from_ref(state);
        let user = authenticate(&parts.headers, &app_state).await?;
        Ok(AuthExtractor(user))
    }
}

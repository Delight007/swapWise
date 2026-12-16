//! JWT verification for Supabase access tokens and SwapWise wallet sessions.
//!
//! Supabase tokens are verified against the project JWKS
//! (`{SUPABASE_URL}/auth/v1/.well-known/jwks.json`) — ES256/P-256 for
//! current projects, with legacy HS256 (`SUPABASE_JWT_SECRET`) still
//! accepted for not-yet-expired tokens. The JWKS is cached with a TTL and
//! re-fetched once when an unknown `kid` is seen, so key rotation is
//! handled without restart. Issuer, expiry and `sub` are validated.
//!
//! Wallet sessions are SwapWise-issued HS256 JWTs (`iss: swapwise-wallet`)
//! verified with `WALLET_SESSION_SECRET`.

use std::time::{Duration, Instant};

use axum::extract::{FromRef, FromRequestParts};
use axum::http::request::Parts;
use axum::http::{header::AUTHORIZATION, HeaderMap};
use jsonwebtoken::jwk::JwkSet;
use jsonwebtoken::{decode, decode_header, Algorithm, DecodingKey, Validation};
use serde::Deserialize;
use tokio::sync::Mutex;

use crate::errors::{ApiResult, AppError};
use crate::state::AppState;

/// Authenticated principal resolved from a Bearer token.
#[derive(Debug, Clone)]
pub struct AuthUser {
    /// `auth.users.id` for Supabase sessions; `wallet:<address>` or the
    /// linked user id for wallet sessions.
    pub user_id: String,
    /// Linked Solana wallet address when the session is wallet-backed.
    pub wallet_address: Option<String>,
    /// `true` when the token was issued by SwapWise (wallet session).
    pub wallet_session: bool,
}

#[derive(Debug, Deserialize)]
struct SupabaseClaims {
    sub: String,
    // `iss`/`exp` are enforced by `Validation`, not read directly.
    #[allow(dead_code)]
    iss: String,
    #[allow(dead_code)]
    exp: usize,
    #[serde(default)]
    #[allow(dead_code)]
    email: Option<String>,
}

#[derive(Debug, Deserialize)]
struct WalletClaims {
    sub: String,
    wallet: String,
    #[allow(dead_code)]
    exp: usize,
}

const JWKS_TTL: Duration = Duration::from_secs(600);

struct JwksCache {
    jwks: Option<JwkSet>,
    fetched_at: Option<Instant>,
}

static JWKS_CACHE: Mutex<Option<JwksCache>> = Mutex::const_new(None);

async fn fetch_jwks(state: &AppState) -> ApiResult<JwkSet> {
    let url = state
        .config
        .supabase_url
        .as_deref()
        .map(|u| format!("{u}/auth/v1/.well-known/jwks.json"))
        .ok_or_else(|| AppError::ProviderUnavailable("Supabase is not configured.".into()))?;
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
    resp.json::<JwkSet>()
        .await
        .map_err(|_| AppError::InvalidProviderResponse("Malformed JWKS response.".into()))
}

/// Return cached JWKS, refreshing when stale. `force` bypasses the TTL —
/// used after an unknown-`kid` miss so rotation is picked up immediately.
async fn get_jwks(state: &AppState, force: bool) -> ApiResult<JwkSet> {
    {
        let guard = JWKS_CACHE.lock().await;
        if let Some(cache) = guard.as_ref() {
            if let (Some(jwks), Some(at)) = (&cache.jwks, cache.fetched_at) {
                if !force && at.elapsed() < JWKS_TTL {
                    return Ok(jwks.clone());
                }
            }
        }
    }
    let jwks = fetch_jwks(state).await?;
    let mut guard = JWKS_CACHE.lock().await;
    *guard = Some(JwksCache {
        jwks: Some(jwks.clone()),
        fetched_at: Some(Instant::now()),
    });
    Ok(jwks)
}

fn supabase_validation(alg: Algorithm, issuer: &str) -> Validation {
    let mut val = Validation::new(alg);
    val.set_issuer(&[issuer]);
    val // aud varies per client — validated by Supabase at issuance
}

/// Verify a Supabase access token. Tries the algorithm declared in the
/// token header: asymmetric (ES256/RS256/EdDSA) via JWKS, HS256 via the
/// legacy JWT secret when configured.
async fn verify_supabase(token: &str, state: &AppState) -> ApiResult<AuthUser> {
    let header = decode_header(token).map_err(|_| AppError::Unauthorized)?;
    let issuer = state
        .config
        .supabase_url
        .as_deref()
        .map(|u| format!("{u}/auth/v1"))
        .unwrap_or_default();

    // Asymmetric path — JWKS.
    if matches!(
        header.alg,
        Algorithm::ES256
            | Algorithm::ES384
            | Algorithm::RS256
            | Algorithm::PS256
            | Algorithm::EdDSA
    ) {
        let kid = header.kid.ok_or(AppError::Unauthorized)?;
        for force in [false, true] {
            let jwks = get_jwks(state, force).await?;
            if let Some(jwk) = jwks.find(&kid) {
                let key = DecodingKey::from_jwk(jwk).map_err(|_| AppError::Unauthorized)?;
                match decode::<SupabaseClaims>(
                    token,
                    &key,
                    &supabase_validation(header.alg, &issuer),
                ) {
                    Ok(data) => {
                        return Ok(AuthUser {
                            user_id: data.claims.sub,
                            wallet_address: None,
                            wallet_session: false,
                        });
                    }
                    Err(e) => {
                        eprintln!("[jwt-debug] supabase decode failed: {e:?} iss={issuer}");
                    }
                }
            } else {
                eprintln!("[jwt-debug] kid {kid} not in jwks (force={force})");
            }
        }
        return Err(AppError::Unauthorized);
    }

    // HS256 legacy path — only when the shared secret is configured.
    if header.alg == Algorithm::HS256 {
        if let Some(secret) = &state.config.supabase_jwt_secret {
            let mut val = Validation::new(Algorithm::HS256);
            val.set_issuer(&[issuer.as_str()]);
            let data =
                decode::<SupabaseClaims>(token, &DecodingKey::from_secret(secret.as_bytes()), &val)
                    .map_err(|_| AppError::Unauthorized)?;
            return Ok(AuthUser {
                user_id: data.claims.sub,
                wallet_address: None,
                wallet_session: false,
            });
        }
    }

    Err(AppError::Unauthorized)
}

/// Extract and verify the Bearer token. Wallet-session JWTs are tried
/// first (issuer `swapwise-wallet`), then Supabase verification.
pub async fn authenticate(headers: &HeaderMap, state: &AppState) -> ApiResult<AuthUser> {
    let token = headers
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or(AppError::Unauthorized)?
        .trim()
        .to_string();
    if token.is_empty() {
        return Err(AppError::Unauthorized);
    }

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

    verify_supabase(&token, state).await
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

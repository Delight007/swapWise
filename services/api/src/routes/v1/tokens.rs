use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

use crate::dto::token::{MintClassification, TokenIdentityResponse, TokenSearchResponse};
use crate::errors::{ApiResult, AppError};
use crate::providers::solana_rpc::{parse_mint_info, AccountKind};
use crate::state::AppState;
use crate::utils::validation::is_solana_mint_address;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/tokens/{mint}/identity", get(token_identity))
        .route("/tokens/search", get(token_search))
}

#[derive(Debug, Deserialize)]
pub struct SearchQuery {
    q: Option<String>,
}

/// GET /api/v1/tokens/search?q=...
///
/// Provider-backed token name/symbol search. Returns CANDIDATES only —
/// mint identity must be verified independently via /tokens/{mint}/identity.
/// Page 1 only (CoinGecko returns up to ~20 pools); not exhaustive.
async fn token_search(
    State(state): State<AppState>,
    Query(params): Query<SearchQuery>,
) -> ApiResult<Json<TokenSearchResponse>> {
    let q = params.q.unwrap_or_default();
    let q = q.trim();
    if q.is_empty() || q.len() > 64 {
        return Err(AppError::Validation(
            "Query `q` must be 1-64 characters.".to_string(),
        ));
    }

    let client = state
        .coingecko
        .as_ref()
        .ok_or_else(|| AppError::ProviderUnavailable("CoinGecko is not configured.".to_string()))?;

    let results = client.search_tokens(q).await?;
    let count = results.len();
    Ok(Json(TokenSearchResponse {
        query: q.to_string(),
        result_count: count,
        results,
        source: "coingecko",
        observed_at: OffsetDateTime::now_utc()
            .format(&Rfc3339)
            .unwrap_or_default(),
    }))
}

/// GET /api/v1/tokens/{mint}/identity
///
/// Verifies what actually exists at a Solana address on-chain. Distinguishes
/// invalid format (400), missing account, non-mint account, SPL Token mint and
/// Token-2022 mint — all as structured 200 responses except the first.
async fn token_identity(
    State(state): State<AppState>,
    Path(mint): Path<String>,
) -> ApiResult<Json<TokenIdentityResponse>> {
    // Reject malformed input before any RPC call.
    if !is_solana_mint_address(&mint) {
        return Err(AppError::Validation(
            "Invalid Solana mint address.".to_string(),
        ));
    }

    let rpc = state.solana_rpc.as_ref().ok_or_else(|| {
        AppError::ProviderUnavailable("Solana RPC is not configured.".to_string())
    })?;

    let value = rpc.get_account_info(&mint).await?;

    let response = match value {
        // Account does not exist — structured negative finding, not an error.
        None => TokenIdentityResponse::missing(&mint),
        Some(v) => {
            let owner = v.get("owner").and_then(|o| o.as_str()).map(str::to_string);
            match owner.as_deref().map(AccountKind::from_owner) {
                Some(AccountKind::SplToken) | Some(AccountKind::Token2022) => {
                    let kind = AccountKind::from_owner(owner.as_deref().unwrap_or_default());
                    let info = parse_mint_info(&v);
                    // Only treat as a mint when parsed type confirms it.
                    let parsed_type = v.pointer("/data/parsed/type").and_then(|t| t.as_str());
                    if parsed_type != Some("mint") {
                        TokenIdentityResponse::not_a_mint(&mint, owner)
                    } else {
                        let (program, classification) = match kind {
                            AccountKind::SplToken => {
                                ("spl-token", MintClassification::SplTokenMint)
                            }
                            _ => ("token-2022", MintClassification::Token2022Mint),
                        };
                        TokenIdentityResponse::mint(&mint, program, classification, owner, info)
                    }
                }
                _ => TokenIdentityResponse::not_a_mint(&mint, owner),
            }
        }
    };

    Ok(Json(response))
}

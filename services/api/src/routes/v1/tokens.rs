use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};

use crate::dto::token::{MintClassification, TokenIdentityResponse};
use crate::errors::{ApiResult, AppError};
use crate::providers::solana_rpc::{parse_mint_info, AccountKind};
use crate::state::AppState;
use crate::utils::validation::is_solana_mint_address;

pub fn router() -> Router<AppState> {
    Router::new().route("/tokens/{mint}/identity", get(token_identity))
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

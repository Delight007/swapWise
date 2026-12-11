use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::Value;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

use crate::dto::token::{
    MintClassification, TokenIdentityResponse, TokenMarketResponse, TokenPoolsResponse,
    TokenSearchResponse,
};
use crate::errors::{ApiResult, AppError};
use crate::providers::solana_rpc::{parse_mint_info, AccountKind};
use crate::state::AppState;
use crate::utils::validation::is_solana_mint_address;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/tokens/{mint}/identity", get(token_identity))
        .route("/tokens/{mint}/pools", get(token_pools))
        .route("/tokens/{mint}/market", get(token_market))
        .route("/tokens/{mint}/pools/{pool}/ohlcv", get(pool_ohlcv))
        .route("/tokens/{mint}/pools/{pool}/trades", get(pool_trades))
        .route("/tokens/{mint}/risk", get(token_risk))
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

/// GET /api/v1/tokens/{mint}/pools
///
/// Liquidity pools for a mint via CoinGecko. Sorted by reported liquidity
/// desc (nulls last). `defaultPoolAddress` is set only when ≥1 pool reports
/// liquidity — a liquidity-based default, NOT a safety recommendation.
/// Page 1 only; not exhaustive.
async fn token_pools(
    State(state): State<AppState>,
    Path(mint): Path<String>,
) -> ApiResult<Json<TokenPoolsResponse>> {
    if !is_solana_mint_address(&mint) {
        return Err(AppError::Validation(
            "Invalid Solana mint address.".to_string(),
        ));
    }
    let client = state
        .coingecko
        .as_ref()
        .ok_or_else(|| AppError::ProviderUnavailable("CoinGecko is not configured.".to_string()))?;

    let pools = client.token_pools(&mint).await?;
    // Default = first pool WITH reported liquidity (list is liquidity-sorted).
    let default_pool_address = pools
        .iter()
        .find(|p| p.liquidity_usd.is_some())
        .and_then(|p| p.pool_address.clone());

    Ok(Json(TokenPoolsResponse {
        mint,
        pools,
        default_pool_address,
        source: "coingecko",
        observed_at: OffsetDateTime::now_utc()
            .format(&Rfc3339)
            .unwrap_or_default(),
    }))
}

/// GET /api/v1/tokens/{mint}/market?pool=<addr>
///
/// Token-level market metrics via CoinGecko. When `pool` is given, its
/// reported liquidity is used and `liquidityPoolAddress` identifies it;
/// otherwise the highest-liquidity returned pool's liquidity is reported —
/// explicitly NOT total token liquidity (pool discovery is non-exhaustive).
async fn token_market(
    State(state): State<AppState>,
    Path(mint): Path<String>,
    Query(q): Query<MarketQuery>,
) -> ApiResult<Json<TokenMarketResponse>> {
    if !is_solana_mint_address(&mint) {
        return Err(AppError::Validation("Invalid Solana mint address.".into()));
    }
    let client = state
        .coingecko
        .as_ref()
        .ok_or_else(|| AppError::ProviderUnavailable("CoinGecko is not configured.".to_string()))?;

    let body = client.token_market(&mint).await?;
    let mut market = crate::providers::coingecko::normalize_market_response(&body);

    // Liquidity is per-pool: resolve from the pools list (non-exhaustive).
    if let Ok(pools) = client.token_pools(&mint).await {
        let chosen = q
            .pool
            .as_deref()
            .and_then(|addr| {
                pools
                    .iter()
                    .find(|p| p.pool_address.as_deref() == Some(addr))
            })
            .or_else(|| pools.iter().find(|p| p.liquidity_usd.is_some()));
        if let Some(p) = chosen {
            if market.liquidity_usd.is_none() {
                market.liquidity_usd = p.liquidity_usd;
            }
            market.liquidity_pool_address = Some(p.pool_address.clone().unwrap_or_default());
        }
    }

    Ok(Json(TokenMarketResponse {
        mint,
        market,
        source: "coingecko",
        observed_at: OffsetDateTime::now_utc()
            .format(&Rfc3339)
            .unwrap_or_default(),
    }))
}

#[derive(Debug, Deserialize)]
pub struct MarketQuery {
    pool: Option<String>,
}

/* ---------- M4.2 — OHLCV ---------- */

#[derive(Debug, Deserialize)]
pub struct OhlcvQuery {
    /// 1d | 1w | 1m — mapped to explicit granularity+limit windows.
    range: Option<String>,
    /// Optional paging cursor (unix seconds) — passed to provider.
    before: Option<i64>,
}

/// GET /api/v1/tokens/{mint}/pools/{pool}/ohlcv?range=1d|1w|1m
///
/// Per-pool candles. Ranges map to: 1d→hour×24, 1w→hour×168, 1m→day×30.
/// Candles are provider data only — missing intervals are never filled.
async fn pool_ohlcv(
    State(state): State<AppState>,
    Path((mint, pool)): Path<(String, String)>,
    Query(q): Query<OhlcvQuery>,
) -> ApiResult<Json<crate::dto::token::OhlcvResponse>> {
    use crate::dto::token::OhlcvResponse;
    if !is_solana_mint_address(&mint) || !is_solana_mint_address(&pool) {
        return Err(AppError::Validation("Invalid Solana address.".into()));
    }
    let (granularity, limit) = match q.range.as_deref().unwrap_or("1w") {
        "1d" => ("hour", 24u32),
        "1w" => ("hour", 168u32),
        "1m" => ("day", 30u32),
        _ => {
            return Err(AppError::Validation(
                "range must be one of: 1d, 1w, 1m".to_string(),
            ))
        }
    };
    let client = state
        .coingecko
        .as_ref()
        .ok_or_else(|| AppError::ProviderUnavailable("CoinGecko is not configured.".to_string()))?;
    let body = client
        .pool_ohlcv(&pool, granularity, 1, limit, q.before)
        .await?;
    let candles = crate::providers::coingecko::normalize_ohlcv(&body);

    // Resolve quote asset via the pools list (non-fatal if unavailable).
    let (quote_symbol, quote_mint) = client
        .token_pools(&mint)
        .await
        .ok()
        .and_then(|pools| {
            pools
                .into_iter()
                .find(|p| p.pool_address.as_deref() == Some(pool.as_str()))
        })
        .map(|p| (p.quote_symbol, p.quote_mint))
        .unwrap_or((None, None));

    Ok(Json(OhlcvResponse {
        mint,
        pool_address: pool,
        range: q.range.unwrap_or_else(|| "1w".to_string()),
        granularity: granularity.to_string(),
        quote_symbol,
        quote_mint,
        candles,
        source: "coingecko",
        observed_at: OffsetDateTime::now_utc()
            .format(&Rfc3339)
            .unwrap_or_default(),
    }))
}

/* ---------- M4.3 — trades ---------- */

#[derive(Debug, Deserialize)]
pub struct TradesQuery {
    limit: Option<u32>,
}

/// GET /api/v1/tokens/{mint}/pools/{pool}/trades?limit=20
async fn pool_trades(
    State(state): State<AppState>,
    Path((mint, pool)): Path<(String, String)>,
    Query(q): Query<TradesQuery>,
) -> ApiResult<Json<crate::dto::token::TradesResponse>> {
    use crate::dto::token::TradesResponse;
    if !is_solana_mint_address(&mint) || !is_solana_mint_address(&pool) {
        return Err(AppError::Validation("Invalid Solana address.".into()));
    }
    let client = state
        .coingecko
        .as_ref()
        .ok_or_else(|| AppError::ProviderUnavailable("CoinGecko is not configured.".to_string()))?;
    let body = client.pool_trades(&pool, q.limit.unwrap_or(20)).await?;
    Ok(Json(TradesResponse {
        mint,
        pool_address: pool,
        trades: crate::providers::coingecko::normalize_trades(&body),
        source: "coingecko",
        observed_at: OffsetDateTime::now_utc()
            .format(&Rfc3339)
            .unwrap_or_default(),
    }))
}

/* ---------- M4.4 — risk evidence ---------- */

/// GET /api/v1/tokens/{mint}/risk
///
/// Evidence aggregation — NO composite score, NO safety verdict.
/// Authorities from verified on-chain identity; liquidity = sum across
/// RETURNED pools only (non-exhaustive, explicitly named); holder
/// concentration only when DAS enumeration completes within page cap.
async fn token_risk(
    State(state): State<AppState>,
    Path(mint): Path<String>,
) -> ApiResult<Json<crate::dto::token::TokenRiskResponse>> {
    use crate::dto::token::{AuthorityStatus, HolderConcentration, TokenRiskResponse};
    if !is_solana_mint_address(&mint) {
        return Err(AppError::Validation("Invalid Solana mint address.".into()));
    }

    // 1) On-chain identity (authorities) — RPC required for verified status.
    let mut mint_auth = AuthorityStatus::Unknown;
    let mut freeze_auth = AuthorityStatus::Unknown;
    let mut is_init = None;
    let mut decimals = None;
    let mut cls = crate::dto::token::MintClassification::Missing;
    if let Some(rpc) = state.solana_rpc.as_ref() {
        if let Ok(Some(v)) = rpc.get_account_info(&mint).await {
            let owner = v.get("owner").and_then(|o| o.as_str()).unwrap_or("");
            let kind = crate::providers::solana_rpc::AccountKind::from_owner(owner);
            if matches!(
                kind,
                crate::providers::solana_rpc::AccountKind::SplToken
                    | crate::providers::solana_rpc::AccountKind::Token2022
            ) {
                cls = match kind {
                    crate::providers::solana_rpc::AccountKind::SplToken => {
                        crate::dto::token::MintClassification::SplTokenMint
                    }
                    _ => crate::dto::token::MintClassification::Token2022Mint,
                };
                let info = crate::providers::solana_rpc::parse_mint_info(&v);
                mint_auth = if info.mint_authority.is_some() {
                    AuthorityStatus::Active
                } else {
                    AuthorityStatus::Revoked
                };
                freeze_auth = if info.freeze_authority.is_some() {
                    AuthorityStatus::Active
                } else {
                    AuthorityStatus::Revoked
                };
                is_init = info.is_initialized;
                decimals = info.decimals.map(u64::from);
            }
        }
    }

    // 2) Pools aggregate (CoinGecko) — non-fatal if unconfigured.
    let (pool_count, liq_sum) = match state.coingecko.as_ref() {
        Some(c) => match c.token_pools(&mint).await {
            Ok(pools) => {
                let n = pools.len();
                let sum = pools.iter().filter_map(|p| p.liquidity_usd).sum::<f64>();
                let sum = if sum > 0.0 { Some(sum) } else { None };
                (n, sum)
            }
            Err(_) => (0, None),
        },
        None => (0, None),
    };

    // 3) Holder concentration via DAS — only when fully enumerated.
    let mut holders = HolderConcentration {
        status: "unavailable",
        holder_count: None,
        top10_pct: None,
        method: None,
        truncated: false,
    };
    if let (Some(rpc), Some(dec)) = (state.solana_rpc.as_ref(), decimals) {
        // Aggregate owner balances across pages (cap 10 pages × 1000).
        let mut balances: std::collections::HashMap<String, f64> = std::collections::HashMap::new();
        let mut key: Option<String> = None;
        let mut complete = true;
        for _ in 0..10 {
            match rpc.get_token_accounts(&mint, 1000, key.as_deref()).await {
                Ok((accounts, next)) => {
                    for a in &accounts {
                        let owner = a
                            .get("owner")
                            .or_else(|| a.pointer("/token_account/owner"))
                            .and_then(Value::as_str)
                            .unwrap_or("");
                        let amt = a
                            .get("amount")
                            .or_else(|| a.pointer("/token_account/amount"))
                            .and_then(Value::as_str)
                            .and_then(|s| s.parse::<f64>().ok())
                            .unwrap_or(0.0);
                        if !owner.is_empty() {
                            *balances.entry(owner.to_string()).or_insert(0.0) += amt;
                        }
                    }
                    match next {
                        Some(k) if !k.is_empty() => key = Some(k),
                        _ => {
                            key = None;
                            break;
                        }
                    }
                }
                Err(_) => {
                    complete = false;
                    break;
                }
            }
        }
        if key.is_some() {
            complete = false; // hit page cap with more remaining
            holders.truncated = true;
        }
        if complete && dec > 0 && !balances.is_empty() {
            let divisor = 10f64.powi(dec as i32);
            let mut vals: Vec<f64> = balances.values().map(|v| v / divisor).collect();
            vals.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
            let total: f64 = vals.iter().sum();
            if total > 0.0 {
                let top10: f64 = vals.iter().take(10).sum();
                holders.status = "calculated";
                holders.holder_count = Some(balances.len() as u64);
                holders.top10_pct = Some((top10 / total) * 100.0);
                holders.method = Some("das-getTokenAccounts-owner-aggregation");
            }
        }
    }

    Ok(Json(TokenRiskResponse {
        mint,
        classification: cls,
        mint_authority_status: mint_auth,
        freeze_authority_status: freeze_auth,
        is_initialized: is_init,
        pool_count,
        reported_liquidity_across_returned_pools_usd: liq_sum,
        holder_concentration: holders,
        sources: vec!["solana-rpc".to_string(), "coingecko".to_string()],
        observed_at: OffsetDateTime::now_utc()
            .format(&Rfc3339)
            .unwrap_or_default(),
    }))
}

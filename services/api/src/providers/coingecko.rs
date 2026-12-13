//! CoinGecko onchain provider — token search via `/onchain/search/pools`.
//!
//! IMPORTANT scope notes:
//! - Searches page 1 only; CoinGecko returns up to ~20 pool results. Results
//!   are NOT exhaustive — no pagination is implemented.
//! - Response is JSON:API-style: pools in `data[]` reference tokens/dexes in
//!   `included[]` via `relationships.*.data.id`. Exact attribute names are
//!   unverified until a live Demo-key call; extraction is defensive.
//! - Candidates are NOT verified identities — `quality` is always "estimated".
//!   Mint truth is established independently via the Solana RPC identity
//!   endpoint (Task 3.1).

use serde_json::Value;

use crate::dto::token::{SearchPool, TokenSearchCandidate};
use crate::errors::AppError;
use crate::utils::validation::is_solana_mint_address;

const SEARCH_PATH: &str = "/onchain/search/pools";

/// CoinGecko client. `api_key` goes in the `x-cg-pro-api-key` header —
/// never in the URL, never logged.
pub struct CoinGeckoClient {
    client: reqwest::Client,
    base_url: String,
    api_key: String,
}

impl Clone for CoinGeckoClient {
    fn clone(&self) -> Self {
        Self {
            client: self.client.clone(),
            base_url: self.base_url.clone(),
            api_key: self.api_key.clone(),
        }
    }
}

impl CoinGeckoClient {
    pub fn new(base_url: impl Into<String>, api_key: impl Into<String>) -> Self {
        Self {
            client: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(10))
                .build()
                .unwrap_or_else(|_| reqwest::Client::new()),
            base_url: base_url.into(),
            api_key: api_key.into(),
        }
    }

    /// `GET /onchain/search/pools?query=&network=solana&include=base_token,quote_token,dex`
    /// Returns normalized, mint-deduped candidates (page 1 only, ≤20 pools).
    pub async fn search_tokens(&self, query: &str) -> Result<Vec<TokenSearchCandidate>, AppError> {
        let url = format!(
            "{}{}?query={}&network=solana&include=base_token,quote_token,dex",
            self.base_url.trim_end_matches('/'),
            SEARCH_PATH,
            urlencoding(query)
        );

        let resp = self
            .client
            .get(&url)
            .header("x-cg-pro-api-key", &self.api_key)
            .header("accept", "application/json")
            .header("user-agent", "swapwise-api/0.1")
            .send()
            .await
            .map_err(|e| {
                if e.is_timeout() {
                    AppError::ProviderTimeout("CoinGecko request timed out.".to_string())
                } else {
                    AppError::ProviderUnavailable("CoinGecko is unavailable.".to_string())
                }
            })?;

        if resp.status() == reqwest::StatusCode::TOO_MANY_REQUESTS {
            return Err(AppError::ProviderRateLimited(
                "CoinGecko rate limit reached.".to_string(),
            ));
        }
        if !resp.status().is_success() {
            return Err(AppError::ProviderUnavailable(
                "CoinGecko request failed.".to_string(),
            ));
        }

        let body: Value = resp.json().await.map_err(|_| {
            AppError::InvalidProviderResponse(
                "CoinGecko returned a malformed response.".to_string(),
            )
        })?;

        normalize_search_response(&body)
    }
}

/// Minimal query escaping — CoinGecko queries are short user text; encode the
/// few characters that break a query string.
fn urlencoding(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            ' ' => "%20".to_string(),
            '&' => "%26".to_string(),
            '=' => "%3D".to_string(),
            '#' => "%23".to_string(),
            '%' => "%25".to_string(),
            '+' => "%2B".to_string(),
            c if c.is_ascii_alphanumeric() || "-._~".contains(c) => c.to_string(),
            c => format!("%{:02X}", c as u32),
        })
        .collect()
}

/// Finds an `included` resource by type+id. Returns None when absent.
fn included<'a>(included: &'a [Value], ty: &str, id: &str) -> Option<&'a Value> {
    included.iter().find(|r| {
        r.get("type").and_then(Value::as_str) == Some(ty)
            && r.get("id").and_then(Value::as_str) == Some(id)
    })
}

/// Resolves a `relationships.<name>.data.id` to its included resource.
fn relationship<'a>(pool: &'a Value, included_list: &'a [Value], rel: &str) -> Option<&'a Value> {
    let id = pool
        .pointer(&format!("/relationships/{rel}/data/id"))
        .and_then(Value::as_str)?;
    let ty = pool
        .pointer(&format!("/relationships/{rel}/data/type"))
        .and_then(Value::as_str)
        .unwrap_or("");
    included(included_list, ty, id)
}

fn attr_str<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.pointer(&format!("/attributes/{key}"))
        .and_then(Value::as_str)
}

fn attr_f64(v: &Value, key: &str) -> Option<f64> {
    v.pointer(&format!("/attributes/{key}")).and_then(|x| {
        x.as_f64()
            .or_else(|| x.as_str().and_then(|s| s.parse().ok()))
    })
}

fn valid_icon_url(u: &str) -> bool {
    (u.starts_with("https://") || u.starts_with("http://")) && u.len() <= 2048
}

/// Normalizes a CoinGecko JSON:API search response into mint-deduped
/// candidates. Pure function — unit-testable without HTTP.
///
/// - `data` missing/not an array → INVALID_PROVIDER_RESPONSE.
/// - `data: []` → Ok(empty) — honest empty result, distinct from malformed.
/// - Pools missing a valid `base_token` relationship or mint are skipped.
/// - ONLY `base_token` produces candidates (approved decision): CoinGecko's
///   onchain convention treats base as the subject token and quote as the
///   pair asset (SOL/USDC). `quote_token` is NEVER used — not even as a
///   fallback — so pair assets can't leak into unrelated searches.
///   LIMITATION: a searched token appearing exclusively as a quote token
///   may be missed; acceptable trade-off, documented.
pub fn normalize_search_response(body: &Value) -> Result<Vec<TokenSearchCandidate>, AppError> {
    let data = body.get("data").and_then(Value::as_array).ok_or_else(|| {
        AppError::InvalidProviderResponse("CoinGecko response missing `data` array.".to_string())
    })?;

    let included_list = body
        .get("included")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    // mint -> candidate (dedupe; pools accumulate in provider order)
    let mut by_mint: Vec<TokenSearchCandidate> = Vec::new();
    let mut index: std::collections::HashMap<String, usize> = std::collections::HashMap::new();

    for pool in data {
        let pool_address = attr_str(pool, "address").map(str::to_string);
        let dex_id = relationship(pool, &included_list, "dex")
            .and_then(|d| attr_str(d, "name").map(str::to_string))
            .or_else(|| {
                pool.pointer("/relationships/dex/data/id")
                    .and_then(Value::as_str)
                    .map(str::to_string)
            });
        let liquidity = attr_f64(pool, "liquidity_usd").or_else(|| attr_f64(pool, "volume_usd"));
        let search_pool = SearchPool {
            pool_address,
            dex_id,
            liquidity_usd: liquidity,
        };

        // base_token only — see module docs for the quote_token decision.
        let rel = "base_token";
        {
            let Some(token_res) = relationship(pool, &included_list, rel) else {
                continue;
            };
            if token_res.get("type").and_then(Value::as_str) != Some("token") {
                continue;
            }
            let Some(mint) = attr_str(token_res, "address") else {
                continue;
            };
            if !is_solana_mint_address(mint) {
                continue;
            }
            let mint = mint.to_string();

            let pos = match index.get(&mint) {
                Some(&i) => i,
                None => {
                    let icon = attr_str(token_res, "image_url")
                        .or_else(|| attr_str(token_res, "icon_url"))
                        .filter(|u| valid_icon_url(u))
                        .map(str::to_string);
                    let cand = TokenSearchCandidate {
                        mint: mint.clone(),
                        name: attr_str(token_res, "name").map(str::to_string),
                        symbol: attr_str(token_res, "symbol").map(str::to_string),
                        network: "solana".to_string(),
                        pools: Vec::new(),
                        icon_url: icon,
                        source: "coingecko".to_string(),
                        quality: "estimated".to_string(),
                    };
                    index.insert(mint.clone(), by_mint.len());
                    by_mint.push(cand);
                    by_mint.len() - 1
                }
            };
            // Attach this pool to the candidate (dedup identical pools too).
            let existing = &by_mint[pos];
            let dup = existing.pools.iter().any(|p| {
                p.pool_address == search_pool.pool_address && p.dex_id == search_pool.dex_id
            });
            if !dup {
                by_mint[pos].pools.push(search_pool.clone());
            }
        }
    }

    Ok(by_mint)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const MINT_A: &str = "So11111111111111111111111111111111111111112";
    const MINT_B: &str = "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v";

    fn sample_body() -> Value {
        json!({
            "data": [
                {
                    "type": "pool", "id": "pool-1",
                    "attributes": { "address": "PoolAddr1111111111111111111111111111111", "liquidity_usd": 1_500_000.0 },
                    "relationships": {
                        "base_token": { "data": { "type": "token", "id": "tok-a" } },
                        "quote_token": { "data": { "type": "token", "id": "tok-b" } },
                        "dex": { "data": { "type": "dex", "id": "dex-1" } }
                    }
                },
                {
                    "type": "pool", "id": "pool-2",
                    "attributes": { "address": "PoolAddr2222222222222222222222222222222" },
                    "relationships": {
                        "base_token": { "data": { "type": "token", "id": "tok-a" } },
                        "dex": { "data": { "type": "dex", "id": "dex-2" } }
                    }
                }
            ],
            "included": [
                { "type": "token", "id": "tok-a",
                  "attributes": { "name": "Wrapped SOL", "symbol": "SOL", "address": MINT_A,
                                  "image_url": "https://example.com/sol.png" } },
                { "type": "token", "id": "tok-b",
                  "attributes": { "name": "USD Coin", "symbol": "USDC", "address": MINT_B } },
                { "type": "dex", "id": "dex-1", "attributes": { "name": "Raydium" } },
                { "type": "dex", "id": "dex-2", "attributes": { "name": "Orca" } }
            ]
        })
    }

    #[test]
    fn dedupes_by_mint_and_merges_pools() {
        let results = normalize_search_response(&sample_body()).unwrap();
        // tok-a (base) appears in pool-1 and pool-2 → 1 candidate, 2 pools.
        // tok-b is quote-only → NOT a candidate.
        assert_eq!(results.len(), 1);
        let sol = results.iter().find(|r| r.mint == MINT_A).unwrap();
        assert_eq!(sol.pools.len(), 2);
        assert_eq!(sol.pools[0].dex_id.as_deref(), Some("Raydium"));
        assert_eq!(sol.pools[0].liquidity_usd, Some(1_500_000.0));
        assert_eq!(sol.name.as_deref(), Some("Wrapped SOL"));
        assert_eq!(sol.quality, "estimated");
        assert_eq!(sol.network, "solana");
    }

    // Regression: pair assets must never become candidates.
    const BONK: &str = "DezXAZ8z7PnrnRJjz3wXBoRgixCa6xjnB7YaB1pPB263";
    const USDC: &str = "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v";

    fn pool_with(quote: Option<&str>) -> Value {
        let mut rels = json!({ "base_token": { "data": { "type": "token", "id": "b" } } });
        if let Some(q) = quote {
            rels["quote_token"] = json!({ "data": { "type": "token", "id": "q" } });
            let _ = q;
        }
        json!({
            "data": [{ "type": "pool", "id": "p", "attributes": {}, "relationships": rels }],
            "included": [
                { "type": "token", "id": "b", "attributes": { "name": "BONK", "symbol": "BONK", "address": BONK } },
                { "type": "token", "id": "q", "attributes": { "name": "PAIR", "symbol": "PAIR", "address": quote.unwrap_or(USDC) } }
            ]
        })
    }

    #[test]
    fn bonk_sol_pool_returns_bonk_not_sol() {
        let body = pool_with(Some("So11111111111111111111111111111111111111112"));
        // overwrite quote token address to SOL mint
        let results = normalize_search_response(&body).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].mint, BONK);
        assert_ne!(
            results[0].mint,
            "So11111111111111111111111111111111111111112"
        );
    }

    #[test]
    fn bonk_usdc_pool_returns_bonk_not_usdc() {
        let results = normalize_search_response(&pool_with(Some(USDC))).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].mint, BONK);
    }

    #[test]
    fn unrelated_pool_assets_do_not_leak() {
        // A SOL/USDC pool where neither matches a "bonk" search must yield
        // candidates only for its base (SOL here) — and in real usage the
        // provider wouldn't return it for "bonk" anyway. What matters:
        // quote USDC never appears.
        let body = json!({
            "data": [{ "type": "pool", "id": "p", "attributes": {},
                "relationships": {
                    "base_token": { "data": { "type": "token", "id": "b" } },
                    "quote_token": { "data": { "type": "token", "id": "q" } }
                } }],
            "included": [
                { "type": "token", "id": "b", "attributes": { "address": "So11111111111111111111111111111111111111112", "symbol": "SOL" } },
                { "type": "token", "id": "q", "attributes": { "address": USDC, "symbol": "USDC" } }
            ]
        });
        let results = normalize_search_response(&body).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(
            results[0].mint,
            "So11111111111111111111111111111111111111112"
        );
        assert!(results.iter().all(|r| r.mint != USDC));
    }

    #[test]
    fn invalid_base_never_falls_back_to_quote() {
        let body = json!({
            "data": [{ "type": "pool", "id": "p", "attributes": {},
                "relationships": {
                    "base_token": { "data": { "type": "token", "id": "b" } },
                    "quote_token": { "data": { "type": "token", "id": "q" } }
                } }],
            "included": [
                { "type": "token", "id": "b", "attributes": { "address": "bad-mint" } },
                { "type": "token", "id": "q", "attributes": { "address": BONK } }
            ]
        });
        let results = normalize_search_response(&body).unwrap();
        assert!(results.is_empty());
    }

    #[test]
    fn empty_data_is_ok_empty_not_error() {
        let results = normalize_search_response(&json!({ "data": [] })).unwrap();
        assert!(results.is_empty());
    }

    #[test]
    fn missing_data_array_is_invalid_response() {
        assert!(normalize_search_response(&json!({})).is_err());
        assert!(normalize_search_response(&json!({ "data": {} })).is_err());
    }

    #[test]
    fn skips_invalid_mint_and_missing_relationship() {
        let body = json!({
            "data": [
                { "type": "pool", "id": "p1", "attributes": {},
                  "relationships": { "base_token": { "data": { "type": "token", "id": "bad" } } } },
                { "type": "pool", "id": "p2", "attributes": {}, "relationships": {} }
            ],
            "included": [
                { "type": "token", "id": "bad",
                  "attributes": { "address": "not-a-mint", "name": "X", "symbol": "X" } }
            ]
        });
        let results = normalize_search_response(&body).unwrap();
        assert!(results.is_empty());
    }

    #[test]
    fn rejects_non_http_icon_urls() {
        let body = json!({
            "data": [{ "type": "pool", "id": "p", "attributes": {},
                "relationships": { "base_token": { "data": { "type": "token", "id": "t" } } } }],
            "included": [{ "type": "token", "id": "t",
                "attributes": { "address": MINT_A, "image_url": "javascript:alert(1)" } }]
        });
        let results = normalize_search_response(&body).unwrap();
        assert_eq!(results[0].icon_url, None);
    }
}

/// Pool record returned by `GET /onchain/networks/solana/tokens/{mint}/pools`.
impl CoinGeckoClient {
    /// Fetches liquidity pools for a mint. Page 1 only.
    /// `reserve_in_usd` maps to our `liquidityUsd` — provider-reported value,
    /// NOT independently verified liquidity.
    pub async fn token_pools(
        &self,
        mint: &str,
    ) -> Result<Vec<crate::dto::token::TokenPool>, AppError> {
        let url = format!(
            "{}/onchain/networks/solana/tokens/{}/pools?include=base_token,quote_token,dex",
            self.base_url.trim_end_matches('/'),
            mint
        );
        let resp = self
            .client
            .get(&url)
            .header("x-cg-pro-api-key", &self.api_key)
            .header("accept", "application/json")
            .header("user-agent", "swapwise-api/0.1")
            .send()
            .await
            .map_err(|e| {
                if e.is_timeout() {
                    AppError::ProviderTimeout("CoinGecko request timed out.".to_string())
                } else {
                    AppError::ProviderUnavailable("CoinGecko is unavailable.".to_string())
                }
            })?;
        if resp.status() == reqwest::StatusCode::TOO_MANY_REQUESTS {
            return Err(AppError::ProviderRateLimited(
                "CoinGecko rate limit reached.".to_string(),
            ));
        }
        if !resp.status().is_success() {
            return Err(AppError::ProviderUnavailable(
                "CoinGecko request failed.".to_string(),
            ));
        }
        let body: Value = resp.json().await.map_err(|_| {
            AppError::InvalidProviderResponse(
                "CoinGecko returned a malformed response.".to_string(),
            )
        })?;
        normalize_pools_response(&body)
    }
}

/// Normalizes the pools JSON:API response. Sorts by reported liquidity
/// descending, nulls last, stable by provider order. Pools without a valid
/// address are skipped. Pure — unit-testable.
pub fn normalize_pools_response(
    body: &Value,
) -> Result<Vec<crate::dto::token::TokenPool>, AppError> {
    use crate::dto::token::TokenPool;
    let data = body.get("data").and_then(Value::as_array).ok_or_else(|| {
        AppError::InvalidProviderResponse(
            "CoinGecko pools response missing `data` array.".to_string(),
        )
    })?;
    let included_list = body
        .get("included")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    let mut pools: Vec<TokenPool> = Vec::new();
    for p in data {
        // Pool address: prefer attributes.address (on-chain), fall back to id.
        let pool_address = attr_str(p, "address")
            .or_else(|| p.get("id").and_then(Value::as_str))
            .map(str::to_string);
        let Some(pool_address) = pool_address else {
            continue;
        };

        let dex_id = relationship(p, &included_list, "dex")
            .and_then(|d| attr_str(d, "name").map(str::to_string))
            .or_else(|| {
                p.pointer("/relationships/dex/data/id")
                    .and_then(Value::as_str)
                    .map(str::to_string)
            });
        // reserve_in_usd is CoinGecko's reported pool liquidity — mapped
        // verbatim; null preserved. Not independently verified.
        let liquidity = attr_f64(p, "reserve_in_usd");

        // Resolve the pool's quote asset via relationships.quote_token →
        // included token (symbol + mint), when present.
        let quote = relationship(p, &included_list, "quote_token");
        pools.push(TokenPool {
            pool_address: Some(pool_address),
            name: attr_str(p, "name").map(str::to_string),
            dex_id,
            liquidity_usd: liquidity,
            quote_symbol: quote.and_then(|q| attr_str(q, "symbol").map(str::to_string)),
            quote_mint: quote.and_then(|q| attr_str(q, "address").map(str::to_string)),
        });
    }

    // Descending liquidity, nulls last, stable (provider order preserved
    // within equal keys via stable sort on index).
    pools.sort_by(|a, b| match (a.liquidity_usd, b.liquidity_usd) {
        (Some(x), Some(y)) => y.partial_cmp(&x).unwrap_or(std::cmp::Ordering::Equal),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    });
    Ok(pools)
}

#[cfg(test)]
mod pool_tests {
    use super::*;
    use serde_json::json;

    fn pools_body() -> Value {
        json!({
            "data": [
                { "type": "pool", "id": "p-low", "attributes": { "address": "PoolLow11111111111111111111111111111111", "reserve_in_usd": 500.0 },
                  "relationships": { "dex": { "data": { "type": "dex", "id": "d1" } } } },
                { "type": "pool", "id": "p-high", "attributes": { "address": "PoolHigh1111111111111111111111111111111", "reserve_in_usd": 90000.0, "name": "Main Pool" },
                  "relationships": { "dex": { "data": { "type": "dex", "id": "d2" } } } },
                { "type": "pool", "id": "p-null", "attributes": { "address": "PoolNull1111111111111111111111111111111" },
                  "relationships": {} }
            ],
            "included": [
                { "type": "dex", "id": "d1", "attributes": { "name": "Orca" } },
                { "type": "dex", "id": "d2", "attributes": { "name": "Raydium" } }
            ]
        })
    }

    #[test]
    fn sorts_by_liquidity_desc_nulls_last() {
        let pools = normalize_pools_response(&pools_body()).unwrap();
        assert_eq!(pools.len(), 3);
        assert_eq!(
            pools[0].pool_address.as_deref(),
            Some("PoolHigh1111111111111111111111111111111")
        );
        assert_eq!(pools[0].liquidity_usd, Some(90000.0));
        assert_eq!(pools[0].dex_id.as_deref(), Some("Raydium"));
        assert_eq!(pools[2].liquidity_usd, None);
    }

    #[test]
    fn missing_data_is_invalid_response() {
        assert!(normalize_pools_response(&json!({})).is_err());
        assert!(normalize_pools_response(&json!({ "data": [] }))
            .unwrap()
            .is_empty());
    }

    #[test]
    fn pools_without_address_are_skipped() {
        let body = json!({ "data": [{ "type": "pool", "attributes": {} }] });
        // falls back to id — "p-noaddr" has no id either → skipped
        assert!(normalize_pools_response(&body).unwrap().is_empty());
    }
}

/* ================= M4.1 — token market data ================= */

use crate::dto::token::TokenMarketData;

impl CoinGeckoClient {
    /// `GET /onchain/networks/solana/tokens/{mint}` — token-level market data.
    /// Schema is docs-only until a live Demo-key call; parsing is defensive.
    pub async fn token_market(&self, mint: &str) -> Result<Value, AppError> {
        self.get_json(&format!(
            "{}/onchain/networks/solana/tokens/{}",
            self.base_url.trim_end_matches('/'),
            mint
        ))
        .await
    }

    /// Shared GET-with-key + error mapping for onchain endpoints.
    async fn get_json(&self, url: &str) -> Result<Value, AppError> {
        let resp = self
            .client
            .get(url)
            .header("x-cg-pro-api-key", &self.api_key)
            .header("accept", "application/json")
            .header("user-agent", "swapwise-api/0.1")
            .send()
            .await
            .map_err(|e| {
                if e.is_timeout() {
                    AppError::ProviderTimeout("CoinGecko request timed out.".to_string())
                } else {
                    AppError::ProviderUnavailable("CoinGecko is unavailable.".to_string())
                }
            })?;
        if resp.status() == reqwest::StatusCode::TOO_MANY_REQUESTS {
            return Err(AppError::ProviderRateLimited(
                "CoinGecko rate limit reached.".to_string(),
            ));
        }
        if !resp.status().is_success() {
            return Err(AppError::ProviderUnavailable(
                "CoinGecko request failed.".to_string(),
            ));
        }
        resp.json().await.map_err(|_| {
            AppError::InvalidProviderResponse(
                "CoinGecko returned a malformed response.".to_string(),
            )
        })
    }

    /// `GET /onchain/networks/solana/pools/{pool}/ohlcv/{granularity}` (M4.2).
    /// `before_timestamp`/`limit` are passed through for paging.
    pub async fn pool_ohlcv(
        &self,
        pool: &str,
        granularity: &str,
        aggregate: u32,
        limit: u32,
        before_timestamp: Option<i64>,
    ) -> Result<Value, AppError> {
        let mut url = format!(
            "{}/onchain/networks/solana/pools/{}/ohlcv/{}?aggregate={}&limit={}",
            self.base_url.trim_end_matches('/'),
            pool,
            granularity,
            aggregate,
            limit
        );
        if let Some(ts) = before_timestamp {
            url.push_str(&format!("&before_timestamp={ts}"));
        }
        self.get_json(&url).await
    }

    /// `GET /onchain/networks/solana/pools/{pool}/trades` (M4.3).
    pub async fn pool_trades(&self, pool: &str, limit: u32) -> Result<Value, AppError> {
        self.get_json(&format!(
            "{}/onchain/networks/solana/pools/{}/trades?limit={}",
            self.base_url.trim_end_matches('/'),
            pool,
            limit.min(50)
        ))
        .await
    }
}

/// Extracts a numeric attribute tolerating string-or-number and nested
/// `attributes`/top-level placement.
fn num_at(v: &Value, keys: &[&str]) -> Option<f64> {
    for k in keys {
        for path in [
            format!("/attributes/{k}"),
            format!("/{k}"),
            format!("/data/attributes/{k}"),
        ] {
            if let Some(x) = v.pointer(&path) {
                if let Some(n) = x
                    .as_f64()
                    .or_else(|| x.as_str().and_then(|s| s.parse().ok()))
                {
                    return Some(n);
                }
            }
        }
    }
    None
}

fn str_at(v: &Value, keys: &[&str]) -> Option<String> {
    for k in keys {
        for path in [
            format!("/attributes/{k}"),
            format!("/{k}"),
            format!("/data/attributes/{k}"),
        ] {
            if let Some(s) = v.pointer(&path).and_then(Value::as_str) {
                return Some(s.to_string());
            }
        }
    }
    None
}

/// Normalizes the token market response. All fields optional — absent data
/// stays null. `marketCapUsd` and `fdvUsd` are NEVER substituted for each
/// other. `liquidity*` describes ONE pool only (see route docs).
pub fn normalize_market_response(body: &Value) -> TokenMarketData {
    let inner = body.get("data").unwrap_or(body);
    TokenMarketData {
        price_usd: num_at(inner, &["price", "price_usd", "current_price"]),
        market_cap_usd: num_at(inner, &["market_cap_usd", "market_cap"]),
        fdv_usd: num_at(inner, &["fdv_usd", "fully_diluted_valuation", "fdv"]),
        volume_24h_usd: num_at(inner, &["volume_usd", "volume_24h_usd", "24h_volume_usd"]),
        liquidity_usd: num_at(inner, &["liquidity_usd", "reserve_in_usd"]),
        liquidity_pool_address: str_at(inner, &["liquidity_pool_address", "top_pool_address"]),
        price_change_24h_pct: num_at(
            inner,
            &[
                "price_change_percentage_24h",
                "price_change_24h",
                "change_24h_pct",
            ],
        ),
        ath_usd: num_at(inner, &["ath_usd", "ath"]),
        atl_usd: num_at(inner, &["atl_usd", "atl"]),
    }
}

#[cfg(test)]
mod market_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn normalizes_nested_attributes_shape() {
        let body = json!({
            "data": { "attributes": {
                "price": 12.34, "market_cap_usd": 1_000_000.0, "fdv_usd": 2_000_000.0,
                "volume_usd": 50_000.0, "price_change_percentage_24h": -3.2
            }}
        });
        let m = normalize_market_response(&body);
        assert_eq!(m.price_usd, Some(12.34));
        assert_eq!(m.market_cap_usd, Some(1_000_000.0));
        assert_eq!(m.fdv_usd, Some(2_000_000.0));
        assert_eq!(m.volume_24h_usd, Some(50_000.0));
        assert_eq!(m.price_change_24h_pct, Some(-3.2));
        // absent fields stay null — never substituted
        assert_eq!(m.liquidity_usd, None);
        assert_eq!(m.ath_usd, None);
    }

    #[test]
    fn string_numbers_and_missing_fields() {
        let body = json!({ "price_usd": "99.5", "fdv": "123" });
        let m = normalize_market_response(&body);
        assert_eq!(m.price_usd, Some(99.5));
        assert_eq!(m.fdv_usd, Some(123.0));
        assert_eq!(m.market_cap_usd, None); // fdv NOT copied into mcap
    }

    #[test]
    fn garbage_body_yields_all_null() {
        let m = normalize_market_response(&json!(null));
        assert_eq!(m.price_usd, None);
        assert_eq!(m.fdv_usd, None);
    }
}

/* ================= M4.2 — OHLCV normalization ================= */

use crate::dto::token::{Candle, PoolTrade, TradeSide};

/// Normalizes a pool OHLCV response defensively. Accepts several plausible
/// shapes: `{data:[{timestamp,open,high,low,close,volume}]}` or
/// `{data:{candles:[...]}}` or `{candles:[...]}`. Entries missing required
/// numeric fields or timestamps are skipped — never interpolated.
/// Output sorted chronologically ascending.
pub fn normalize_ohlcv(body: &Value) -> Vec<Candle> {
    let arr = ["/data", "/candles", "/data/candles", "/data/data"]
        .iter()
        .find_map(|p| body.pointer(p).and_then(Value::as_array))
        .cloned()
        .unwrap_or_default();

    let mut candles: Vec<Candle> = arr
        .iter()
        .filter_map(|c| {
            // timestamp: unix seconds (number) or ISO string at common keys
            let t = ["timestamp", "t", "time", "block_time"]
                .iter()
                .find_map(|k| {
                    c.get(*k).and_then(|v| {
                        v.as_i64()
                            .or_else(|| v.as_str().and_then(|s| s.parse::<i64>().ok()))
                    })
                })?;
            let num = |keys: &[&str]| -> Option<f64> {
                keys.iter().find_map(|k| {
                    c.get(*k).and_then(|v| {
                        v.as_f64()
                            .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
                    })
                })
            };
            Some(Candle {
                t,
                o: num(&["open", "o"])?,
                h: num(&["high", "h"])?,
                l: num(&["low", "l"])?,
                c: num(&["close", "c"])?,
                v: num(&["volume", "v"]),
            })
        })
        .collect();
    candles.sort_by_key(|c| c.t);
    candles.truncate(1000);
    candles
}

/* ================= M4.3 — trades normalization ================= */

/// Normalizes pool trades. `side` is set ONLY for explicit buy/sell values;
/// unknown direction stays null. tx_hash only when it looks like a Solana
/// signature (base58, 80-90 chars). Missing fields stay null.
pub fn normalize_trades(body: &Value) -> Vec<PoolTrade> {
    let arr = ["/data", "/trades", "/data/trades"]
        .iter()
        .find_map(|p| body.pointer(p).and_then(Value::as_array))
        .cloned()
        .unwrap_or_default();

    arr.iter()
        .take(50)
        .map(|t| {
            let side = ["kind", "side", "type", "tx_type"]
                .iter()
                .filter_map(|k| t.get(*k).and_then(Value::as_str))
                .find_map(|s| match s.to_ascii_lowercase().as_str() {
                    "buy" => Some(TradeSide::Buy),
                    "sell" => Some(TradeSide::Sell),
                    _ => None,
                });
            let num = |keys: &[&str]| -> Option<f64> {
                keys.iter().find_map(|k| {
                    t.get(*k).and_then(|v| {
                        v.as_f64()
                            .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
                    })
                })
            };
            let tx = ["tx_hash", "signature", "txHash"]
                .iter()
                .filter_map(|k| t.get(*k).and_then(Value::as_str))
                .find(|s| crate::utils::validation::is_solana_signature(s))
                .map(str::to_string);
            PoolTrade {
                side,
                price_usd: num(&["price_usd", "price", "priceUsd"]),
                amount_usd: num(&["volume_usd", "amount_usd", "volumeUsd", "amount_usd"]),
                tx_hash: tx,
                block_time: ["block_time", "timestamp", "time"]
                    .iter()
                    .find_map(|k| t.get(*k).and_then(Value::as_i64)),
                maker: ["from_address", "maker", "wallet", "trader"]
                    .iter()
                    .filter_map(|k| t.get(*k).and_then(Value::as_str))
                    .find(|s| crate::utils::validation::is_solana_mint_address(s) || s.len() <= 64)
                    .map(str::to_string),
            }
        })
        .collect()
}

#[cfg(test)]
mod m42_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn ohlcv_normalizes_and_sorts() {
        let body = json!({"data": [
            {"timestamp": 300, "open": 2.0, "high": 3.0, "low": 1.5, "close": 2.5, "volume": 100.0},
            {"timestamp": 100, "open": 1.0, "high": 1.2, "low": 0.9, "close": 1.1},
            {"timestamp": 200, "open": "bad", "high": 1.4, "low": 1.0, "close": 1.3}, // skipped
            {"timestamp": 200, "open": 1.3, "high": 1.5, "low": 1.2, "close": 1.4, "volume": "50"}
        ]});
        let c = normalize_ohlcv(&body);
        assert_eq!(c.len(), 3);
        assert_eq!(c[0].t, 100);
        assert_eq!(c[2].t, 300);
        assert_eq!(c[2].v, Some(100.0));
        assert_eq!(c[0].v, None);
    }

    #[test]
    fn ohlcv_missing_fields_skipped() {
        let body = json!({"candles": [{"timestamp": 1, "open": 1.0}]});
        assert!(normalize_ohlcv(&body).is_empty());
        assert!(normalize_ohlcv(&json!({})).is_empty());
    }

    #[test]
    fn trades_side_only_when_explicit() {
        let body = json!({"data": [
            {"kind": "buy", "price_usd": 1.5, "volume_usd": 200.0, "tx_hash": "Sig111"},
            {"type": "unknown_dir", "price_usd": 1.6},
            {"side": "sell", "block_time": 1700000000}
        ]});
        let t = normalize_trades(&body);
        assert_eq!(t.len(), 3);
        assert_eq!(t[0].side, Some(TradeSide::Buy));
        assert_eq!(t[0].price_usd, Some(1.5));
        assert_eq!(t[1].side, None); // unknown stays unknown
        assert_eq!(t[2].side, Some(TradeSide::Sell));
        assert_eq!(t[2].block_time, Some(1700000000));
    }
}

//! Request/response DTOs for token endpoints. Serde types only.

use serde::Serialize;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

/// Response for `GET /api/v1/tokens/{mint}/identity`.
///
/// `classification` is the authoritative outcome; field-level nulls mean the
/// data was not available — never coerced to zero or "safe".
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenIdentityResponse {
    pub mint: String,
    /// What the chain actually contains at this address.
    pub classification: MintClassification,
    /// Present only for supported token mints.
    pub token_program: Option<String>,
    pub decimals: Option<u8>,
    /// Raw supply string — preserved exactly as reported.
    pub supply: Option<String>,
    pub mint_authority: Option<String>,
    pub freeze_authority: Option<String>,
    pub is_initialized: Option<bool>,
    /// The account's actual owner program id (base58).
    pub owner_program: Option<String>,
    pub source: &'static str,
    pub observed_at: String,
    pub quality: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum MintClassification {
    /// Account does not exist on-chain.
    Missing,
    /// Account exists but is not owned by a supported token program.
    NotATokenMint,
    /// Valid classic SPL Token mint.
    SplTokenMint,
    /// Valid Token-2022 mint.
    #[serde(rename = "token-2022-mint")]
    Token2022Mint,
}

impl TokenIdentityResponse {
    pub fn missing(mint: &str) -> Self {
        Self::base(mint, MintClassification::Missing)
    }

    pub fn not_a_mint(mint: &str, owner: Option<String>) -> Self {
        let mut r = Self::base(mint, MintClassification::NotATokenMint);
        r.owner_program = owner;
        r
    }

    pub fn mint(
        mint: &str,
        program: &'static str,
        classification: MintClassification,
        owner: Option<String>,
        info: crate::providers::solana_rpc::MintInfo,
    ) -> Self {
        let mut r = Self::base(mint, classification);
        r.token_program = Some(program.to_string());
        r.owner_program = owner;
        r.decimals = info.decimals;
        r.supply = info.supply;
        r.mint_authority = info.mint_authority;
        r.freeze_authority = info.freeze_authority;
        r.is_initialized = info.is_initialized;
        r
    }

    fn base(mint: &str, classification: MintClassification) -> Self {
        Self {
            mint: mint.to_string(),
            classification,
            token_program: None,
            decimals: None,
            supply: None,
            mint_authority: None,
            freeze_authority: None,
            is_initialized: None,
            owner_program: None,
            source: "solana-rpc",
            observed_at: OffsetDateTime::now_utc()
                .format(&Rfc3339)
                .unwrap_or_default(),
            // A definitive on-chain answer (exists / doesn't exist / wrong
            // program) is a verified observation.
            quality: "verified",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::solana_rpc::MintInfo;
    use serde_json::{json, Value};

    fn masked(v: Value) -> Value {
        let mut v = v;
        if let Some(obj) = v.as_object_mut() {
            obj.insert("observedAt".to_string(), json!("<normalized>"));
        }
        v
    }

    fn fixture(name: &str) -> Value {
        let path = format!(
            "{}/../../packages/api-contracts/fixtures/{name}",
            env!("CARGO_MANIFEST_DIR")
        );
        let raw = std::fs::read_to_string(&path).expect("fixture must exist");
        masked(serde_json::from_str(&raw).unwrap())
    }

    #[test]
    fn spl_mint_matches_fixture() {
        let dto = TokenIdentityResponse::mint(
            "So11111111111111111111111111111111111111112",
            "spl-token",
            MintClassification::SplTokenMint,
            Some("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA".to_string()),
            MintInfo {
                decimals: Some(9),
                supply: Some("1000000000000000".to_string()),
                mint_authority: Some("11111111111111111111111111111111".to_string()),
                freeze_authority: None,
                is_initialized: Some(true),
            },
        );
        assert_eq!(
            masked(serde_json::to_value(&dto).unwrap()),
            fixture("token.identity.spl-mint.json")
        );
    }

    #[test]
    fn token2022_mint_matches_fixture() {
        let dto = TokenIdentityResponse::mint(
            "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb",
            "token-2022",
            MintClassification::Token2022Mint,
            Some("TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb".to_string()),
            MintInfo {
                decimals: Some(6),
                supply: Some("5000000000000".to_string()),
                mint_authority: None,
                freeze_authority: Some("11111111111111111111111111111111".to_string()),
                is_initialized: Some(true),
            },
        );
        assert_eq!(
            masked(serde_json::to_value(&dto).unwrap()),
            fixture("token.identity.token-2022-mint.json")
        );
    }

    #[test]
    fn missing_matches_fixture() {
        let dto = TokenIdentityResponse::missing("So11111111111111111111111111111111111111112");
        assert_eq!(
            masked(serde_json::to_value(&dto).unwrap()),
            fixture("token.identity.missing.json")
        );
    }

    #[test]
    fn not_a_mint_matches_fixture() {
        let dto = TokenIdentityResponse::not_a_mint(
            "So11111111111111111111111111111111111111112",
            Some("11111111111111111111111111111111".to_string()),
        );
        assert_eq!(
            masked(serde_json::to_value(&dto).unwrap()),
            fixture("token.identity.not-a-mint.json")
        );
    }
}

/// One liquidity pool where a candidate mint was discovered.
/// `pool_address` is the pool account — NEVER the token mint.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchPool {
    pub pool_address: Option<String>,
    pub dex_id: Option<String>,
    /// Pool-level liquidity in USD, only when the provider reports it.
    pub liquidity_usd: Option<f64>,
}

/// A mint-deduped token candidate from provider search.
/// Candidates are NOT verified — `quality` is always "estimated".
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenSearchCandidate {
    /// Solana mint address (validated base58, 32 bytes).
    pub mint: String,
    pub name: Option<String>,
    pub symbol: Option<String>,
    /// Network where the token was discovered.
    pub network: String,
    /// Pools where this mint appeared, in provider order.
    pub pools: Vec<SearchPool>,
    pub icon_url: Option<String>,
    pub source: String,
    pub quality: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenSearchResponse {
    pub query: String,
    pub result_count: usize,
    pub results: Vec<TokenSearchCandidate>,
    pub source: &'static str,
    /// Response-level freshness — single timestamp for the whole result set.
    pub observed_at: String,
}

/// A liquidity pool for a token mint (provider-reported data only).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenPool {
    /// On-chain pool account address.
    pub pool_address: Option<String>,
    pub name: Option<String>,
    pub dex_id: Option<String>,
    /// Provider-reported liquidity (CoinGecko `reserve_in_usd`).
    /// NOT independently verified; null when unreported.
    pub liquidity_usd: Option<f64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenPoolsResponse {
    pub mint: String,
    pub pools: Vec<TokenPool>,
    /// Highest-liquidity pool address — set ONLY when at least one pool has
    /// reported liquidity. A liquidity-based default, NOT a safety
    /// recommendation. Null when all liquidity is unreported → UI must
    /// require explicit user selection.
    pub default_pool_address: Option<String>,
    pub source: &'static str,
    /// Page-1 results only — not exhaustive.
    pub observed_at: String,
}

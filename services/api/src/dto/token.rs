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

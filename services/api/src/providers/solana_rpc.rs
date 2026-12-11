//! Solana JSON-RPC client (getAccountInfo, jsonParsed encoding).
//!
//! Provider-agnostic: works with Helius (`?api-key=` in URL), public RPC, or
//! any compatible endpoint. The URL — including any embedded key — stays
//! backend-only and is never logged.

use serde_json::{json, Value};

use crate::errors::AppError;

const SPL_TOKEN_PROGRAM: &str = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";
const TOKEN_2022_PROGRAM: &str = "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb";

#[derive(Debug)]
pub enum RpcError {
    /// Connect/IO/timeout failure — provider unreachable.
    Unavailable,
    /// Request exceeded the configured timeout.
    Timeout,
    /// HTTP success but body is not a valid JSON-RPC response.
    InvalidResponse,
    /// JSON-RPC returned an error object.
    RpcError(String),
}

impl From<RpcError> for AppError {
    fn from(e: RpcError) -> Self {
        match e {
            RpcError::Unavailable => {
                AppError::ProviderUnavailable("Solana RPC is unavailable.".to_string())
            }
            RpcError::Timeout => AppError::ProviderTimeout("Solana RPC timed out.".to_string()),
            RpcError::InvalidResponse => AppError::InvalidProviderResponse(
                "Solana RPC returned an unexpected response.".to_string(),
            ),
            RpcError::RpcError(_) => {
                AppError::ProviderUnavailable("Solana RPC returned an error.".to_string())
            }
        }
    }
}

/// Minimal JSON-RPC client for account reads.
#[derive(Clone)]
pub struct SolanaRpc {
    client: reqwest::Client,
    url: String,
}

impl SolanaRpc {
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            client: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(10))
                .build()
                .unwrap_or_else(|_| reqwest::Client::new()),
            url: url.into(),
        }
    }

    /// Returns the parsed `result.value` for `getAccountInfo`, or `None` when
    /// the account does not exist on-chain.
    pub async fn get_account_info(&self, pubkey: &str) -> Result<Option<Value>, RpcError> {
        let body = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "getAccountInfo",
            "params": [pubkey, { "encoding": "jsonParsed" }],
        });

        let resp = self
            .client
            .post(&self.url)
            .json(&body)
            .send()
            .await
            .map_err(|e| {
                if e.is_timeout() {
                    RpcError::Timeout
                } else {
                    RpcError::Unavailable
                }
            })?;

        if !resp.status().is_success() {
            return Err(RpcError::Unavailable);
        }

        let v: Value = resp.json().await.map_err(|_| RpcError::InvalidResponse)?;

        if let Some(err) = v.get("error") {
            let msg = err
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("unknown")
                .to_string();
            return Err(RpcError::RpcError(msg));
        }

        // `result.value` is JSON null for nonexistent accounts — map to None.
        Ok(match v.pointer("/result/value") {
            Some(Value::Null) | None => None,
            Some(v) => Some(v.clone()),
        })
    }
}

/// What kind of on-chain account this is, from the RPC `owner` field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum AccountKind {
    /// Owned by the classic SPL Token program.
    SplToken,
    /// Owned by the Token-2022 program.
    Token2022,
    /// Owned by some other program — not a supported token mint.
    Other,
}

impl AccountKind {
    pub fn from_owner(owner: &str) -> Self {
        match owner {
            SPL_TOKEN_PROGRAM => Self::SplToken,
            TOKEN_2022_PROGRAM => Self::Token2022,
            _ => Self::Other,
        }
    }
}

/// Parsed mint fields extracted from a `jsonParsed` mint account.
#[derive(Debug, Clone, Default)]
pub struct MintInfo {
    pub decimals: Option<u8>,
    /// Raw supply string exactly as reported — never parsed to a number,
    /// preserving precision (Token-2022 supplies can exceed u64 display safety
    /// in downstream formatting).
    pub supply: Option<String>,
    pub mint_authority: Option<String>,
    pub freeze_authority: Option<String>,
    pub is_initialized: Option<bool>,
}

/// Extracts mint fields from a jsonParsed account value. Only call this after
/// `AccountKind` confirms the owner is a supported token program — parsed
/// payloads are not guaranteed identical across programs.
pub fn parse_mint_info(value: &Value) -> MintInfo {
    let info = value
        .pointer("/data/parsed/info")
        .cloned()
        .unwrap_or(Value::Null);

    MintInfo {
        decimals: info
            .get("decimals")
            .and_then(Value::as_u64)
            .map(|d| d as u8),
        supply: info.get("supply").and_then(|s| {
            s.as_str()
                .map(str::to_string)
                .or_else(|| s.as_u64().map(|n| n.to_string()))
        }),
        mint_authority: info
            .get("mintAuthority")
            .and_then(Value::as_str)
            .map(str::to_string),
        freeze_authority: info
            .get("freezeAuthority")
            .and_then(Value::as_str)
            .map(str::to_string),
        is_initialized: info.get("isInitialized").and_then(Value::as_bool),
    }
}

impl SolanaRpc {
    /// Helius DAS `getTokenAccounts` — token accounts for a mint with owner.
    /// Returns (accounts, pagination_key). Accounts: {owner, amount(str), mint}.
    pub async fn get_token_accounts(
        &self,
        mint: &str,
        limit: u32,
        pagination_key: Option<&str>,
    ) -> Result<(Vec<Value>, Option<String>), RpcError> {
        let mut params = json!({ "mint": mint, "limit": limit });
        if let Some(k) = pagination_key {
            params["paginationKey"] = json!(k);
        }
        let body = json!({
            "jsonrpc": "2.0", "id": 1,
            "method": "getTokenAccounts",
            "params": [params],
        });
        let resp = self
            .client
            .post(&self.url)
            .json(&body)
            .send()
            .await
            .map_err(|e| {
                if e.is_timeout() {
                    RpcError::Timeout
                } else {
                    RpcError::Unavailable
                }
            })?;
        if !resp.status().is_success() {
            return Err(RpcError::Unavailable);
        }
        let v: Value = resp.json().await.map_err(|_| RpcError::InvalidResponse)?;
        if let Some(err) = v.get("error") {
            return Err(RpcError::RpcError(
                err.get("message")
                    .and_then(Value::as_str)
                    .unwrap_or("rpc error")
                    .to_string(),
            ));
        }
        let result = v.pointer("/result").cloned().unwrap_or(Value::Null);
        let accounts = result
            .get("tokenAccounts")
            .or_else(|| result.get("token_accounts"))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let key = result
            .get("paginationKey")
            .or_else(|| result.get("pagination_key"))
            .and_then(Value::as_str)
            .map(str::to_string);
        Ok((accounts, key))
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owner_classification() {
        assert_eq!(
            AccountKind::from_owner(SPL_TOKEN_PROGRAM),
            AccountKind::SplToken
        );
        assert_eq!(
            AccountKind::from_owner(TOKEN_2022_PROGRAM),
            AccountKind::Token2022
        );
        assert_eq!(
            AccountKind::from_owner("11111111111111111111111111111111"),
            AccountKind::Other
        );
    }

    #[test]
    fn parses_spl_mint_fixture() {
        // Shape of a real getAccountInfo jsonParsed response for a mint.
        let v = json!({
            "data": {
                "program": "spl-token",
                "parsed": {
                    "type": "mint",
                    "info": {
                        "decimals": 9,
                        "supply": "12345678901234567890",
                        "mintAuthority": "So11111111111111111111111111111111111111112",
                        "freezeAuthority": null,
                        "isInitialized": true
                    }
                }
            }
        });
        let info = parse_mint_info(&v);
        assert_eq!(info.decimals, Some(9));
        assert_eq!(info.supply.as_deref(), Some("12345678901234567890"));
        assert_eq!(
            info.mint_authority.as_deref(),
            Some("So11111111111111111111111111111111111111112")
        );
        assert_eq!(info.freeze_authority, None);
        assert_eq!(info.is_initialized, Some(true));
    }

    #[test]
    fn parses_mint_with_numeric_supply_and_missing_fields() {
        let v = json!({
            "data": { "parsed": { "info": { "supply": 42 } } }
        });
        let info = parse_mint_info(&v);
        assert_eq!(info.supply.as_deref(), Some("42"));
        assert_eq!(info.decimals, None);
        assert_eq!(info.mint_authority, None);
    }

    #[test]
    fn missing_parsed_section_yields_empty_info() {
        let v = json!({ "data": { "program": "spl-token" } });
        let info = parse_mint_info(&v);
        assert_eq!(info.decimals, None);
        assert_eq!(info.supply, None);
    }
}

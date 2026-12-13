//! Auth + account DTOs (camelCase JSON contract).

use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WalletChallengeRequest {
    pub address: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WalletChallengeResponse {
    pub nonce: String,
    pub message: String,
    pub expires_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WalletVerifyRequest {
    pub address: String,
    pub nonce: String,
    pub signature: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WalletVerifyResponse {
    /// SwapWise-issued wallet session JWT (HS256, `iss: swapwise-wallet`).
    pub access_token: String,
    pub token_type: &'static str,
    pub expires_at: String,
    pub wallet_address: String,
    /// `auth.users.id` when the wallet is linked to an account; null for
    /// wallet-only sessions.
    pub user_id: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MeResponse {
    pub user_id: String,
    pub wallet_address: Option<String>,
    pub wallet_session: bool,
    pub profile: Option<ProfileDto>,
    pub wallets: Vec<WalletDto>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileDto {
    pub username: Option<String>,
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WalletDto {
    pub address: String,
    pub is_primary: bool,
    pub verified_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkWalletRequest {
    pub address: String,
    pub nonce: String,
    pub signature: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnlinkWalletRequest {
    pub address: String,
    pub nonce: String,
    pub signature: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchlistItemDto {
    pub id: String,
    pub mint: String,
    pub note: Option<String>,
    pub added_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchlistDto {
    pub id: String,
    pub name: String,
    pub items: Vec<WatchlistItemDto>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddWatchlistItemRequest {
    pub mint: String,
    pub note: Option<String>,
}

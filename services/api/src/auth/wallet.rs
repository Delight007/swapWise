//! Solana wallet signature authentication.
//!
//! Flow: client requests a challenge (nonce + domain-bound message),
//! the wallet signs it off-chain (Phantom `signMessage` — no transaction,
//! no keys leave the device), and the backend verifies the ed25519
//! signature against the wallet's public key before issuing a session.
//!
//! Nonces are single-use and expire after `CHALLENGE_TTL` seconds,
//! providing replay protection. Challenges live in memory — acceptable
//! for a single-instance MVP; move to Redis/DB for multi-instance.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use ed25519_dalek::{Signature, VerifyingKey};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::errors::{ApiResult, AppError};

const CHALLENGE_TTL_SECS: u64 = 300;
#[derive(Debug, Clone)]
pub struct WalletChallenge {
    pub nonce: String,
    pub address: String,
    pub message: String,
    pub expires_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredChallenge {
    pub address: String,
    pub message: String,
    pub expires_at: u64,
}

/// In-memory single-use challenge store.
#[derive(Default, Clone)]
pub struct ChallengeStore {
    inner: Arc<Mutex<HashMap<String, StoredChallenge>>>,
}

impl ChallengeStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Issue a new challenge for `address`. Returns nonce + message.
    pub fn issue(&self, address: &str, app_domain: &str) -> WalletChallenge {
        let nonce = Uuid::new_v4().simple().to_string();
        let expires_at = now_secs() + CHALLENGE_TTL_SECS;
        let message = format!(
            "swapwise.auth\nwallet:{address}\ndomain:{app_domain}\nnonce:{nonce}\nexp:{expires_at}"
        );
        self.inner.lock().unwrap().insert(
            nonce.clone(),
            StoredChallenge {
                address: address.to_string(),
                message: message.clone(),
                expires_at,
            },
        );
        WalletChallenge {
            nonce,
            address: address.to_string(),
            message,
            expires_at,
        }
    }

    /// Consume a challenge (single-use). Errors on unknown/expired nonce.
    pub fn consume(&self, nonce: &str) -> ApiResult<StoredChallenge> {
        let mut guard = self.inner.lock().unwrap();
        let ch = guard
            .remove(nonce)
            .ok_or_else(|| AppError::Validation("Unknown or expired nonce.".into()))?;
        if ch.expires_at < now_secs() {
            return Err(AppError::Validation("Challenge expired.".into()));
        }
        Ok(ch)
    }

    /// Periodic sweep of expired entries (call opportunistically).
    pub fn sweep(&self) {
        let now = now_secs();
        self.inner.lock().unwrap().retain(|_, c| c.expires_at > now);
    }
}

/// Verify a base58 Solana address is a valid ed25519 public key encoding.
pub fn validate_wallet_address(address: &str) -> ApiResult<()> {
    let decoded = bs58::decode(address)
        .into_vec()
        .map_err(|_| AppError::Validation("Invalid wallet address.".into()))?;
    if decoded.len() != 32 {
        return Err(AppError::Validation(
            "Wallet address must decode to 32 bytes.".into(),
        ));
    }
    Ok(())
}

/// Verify an ed25519 signature over `message` for `address`.
/// Phantom `signMessage` returns a 64-byte signature; the address is the
/// base58-encoded 32-byte ed25519 public key.
pub fn verify_signature(address: &str, message: &str, signature_b58: &str) -> ApiResult<()> {
    validate_wallet_address(address)?;
    let pubkey_bytes = bs58::decode(address)
        .into_vec()
        .map_err(|_| AppError::Validation("Invalid wallet address.".into()))?;
    let sig_bytes = bs58::decode(signature_b58)
        .into_vec()
        .map_err(|_| AppError::Validation("Invalid signature encoding.".into()))?;
    if sig_bytes.len() != 64 {
        return Err(AppError::Validation("Signature must be 64 bytes.".into()));
    }
    let pubkey = VerifyingKey::from_bytes(
        pubkey_bytes
            .as_slice()
            .try_into()
            .map_err(|_| AppError::Validation("Invalid pubkey length.".into()))?,
    )
    .map_err(|_| AppError::Validation("Invalid public key.".into()))?;
    let sig = Signature::from_slice(&sig_bytes)
        .map_err(|_| AppError::Validation("Malformed signature.".into()))?;
    use ed25519_dalek::Verifier;
    pubkey
        .verify(message.as_bytes(), &sig)
        .map_err(|_| AppError::Unauthorized)
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    fn keypair() -> (SigningKey, String) {
        let sk = SigningKey::from_bytes(&[7u8; 32]);
        let pk = sk.verifying_key().to_bytes();
        (sk, bs58::encode(pk).into_string())
    }

    #[test]
    fn challenge_is_single_use_and_domain_bound() {
        let store = ChallengeStore::new();
        let ch = store.issue("addr", "app.example.com");
        assert!(ch.message.contains("domain:app.example.com"));
        assert!(ch.message.contains("wallet:addr"));
        // First consume succeeds, second fails (replay protection).
        assert!(store.consume(&ch.nonce).is_ok());
        assert!(store.consume(&ch.nonce).is_err());
    }

    #[test]
    fn challenge_unknown_nonce_rejected() {
        let store = ChallengeStore::new();
        assert!(store.consume("nonexistent").is_err());
    }

    #[test]
    fn valid_signature_verifies() {
        let (sk, addr) = keypair();
        let msg = "swapwise.auth\ntest";
        let sig = sk.sign(msg.as_bytes());
        let sig_b58 = bs58::encode(sig.to_bytes()).into_string();
        assert!(verify_signature(&addr, msg, &sig_b58).is_ok());
    }

    #[test]
    fn wrong_message_signature_fails() {
        let (sk, addr) = keypair();
        let sig = sk.sign(b"other message");
        let sig_b58 = bs58::encode(sig.to_bytes()).into_string();
        assert!(verify_signature(&addr, "expected", &sig_b58).is_err());
    }

    #[test]
    fn invalid_address_rejected() {
        assert!(validate_wallet_address("0OIl").is_err());
        assert!(validate_wallet_address(&bs58::encode([0u8; 31]).into_string()).is_err());
    }
}

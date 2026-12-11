/// Solana addresses are base58-encoded 32-byte values (typically 32–44 chars).
/// Validation performs a real base58 decode — no format guessing.
///
/// Returns true when `s` base58-decodes to exactly 32 bytes.
pub fn is_solana_address(s: &str) -> bool {
    if s.is_empty() || s.len() > 64 {
        return false;
    }
    bs58::decode(s)
        .into_vec()
        .map(|bytes| bytes.len() == 32)
        .unwrap_or(false)
}

/// Alias kept for call-site readability at token endpoints.
pub fn is_solana_mint_address(s: &str) -> bool {
    is_solana_address(s)
}

/// Raw token amounts must be decimal digit strings (base units). Rejects
/// signs, decimals, whitespace and empty input. Length is bounded to stay
/// within u128 range for safe parsing downstream.
pub fn is_valid_amount_raw(s: &str) -> bool {
    !s.is_empty() && s.len() <= 39 && s.bytes().all(|b| b.is_ascii_digit())
}

/// Solana transaction signature: base58, decodes to exactly 64 bytes.
pub fn is_solana_signature(s: &str) -> bool {
    if s.len() < 80 || s.len() > 90 || !s.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return false;
    }
    bs58::decode(s)
        .into_vec()
        .map(|v| v.len() == 64)
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_real_mint_addresses() {
        // WSOL mint and a well-known mint — both decode to 32 bytes.
        assert!(is_solana_mint_address(
            "So11111111111111111111111111111111111111112"
        ));
        assert!(is_solana_mint_address(
            "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v"
        ));
        assert!(is_solana_address(
            "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb"
        ));
    }

    #[test]
    fn rejects_invalid_addresses() {
        assert!(!is_solana_address(""));
        assert!(!is_solana_address("not-an-address"));
        assert!(!is_solana_address("0OIl")); // too short / decodes <32 bytes
        assert!(!is_solana_address(&"1".repeat(100))); // too long
                                                       // Valid base58 charset but wrong decoded length (31 zero bytes).
        assert!(!is_solana_address(&"1".repeat(31)));
        // Non-base58 characters.
        assert!(!is_solana_address(
            "So1111111111111111111111111111111111111111!"
        ));
        assert!(!is_solana_address(
            "So 11111111111111111111111111111111111111112"
        ));
    }

    #[test]
    fn amount_raw_validation() {
        assert!(is_valid_amount_raw("0"));
        assert!(is_valid_amount_raw("1000000000"));
        assert!(!is_valid_amount_raw(""));
        assert!(!is_valid_amount_raw("-1"));
        assert!(!is_valid_amount_raw("1.5"));
        assert!(!is_valid_amount_raw(" 100"));
        assert!(!is_valid_amount_raw("1e9"));
        assert!(!is_valid_amount_raw(&"1".repeat(40)));
    }
}

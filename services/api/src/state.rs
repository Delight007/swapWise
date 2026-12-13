use sqlx::PgPool;

use crate::auth::wallet::ChallengeStore;
use crate::config::AppConfig;
use crate::providers::coingecko::CoinGeckoClient;
use crate::providers::solana_rpc::SolanaRpc;

/// Shared application state injected into Axum handlers.
#[derive(Clone)]
pub struct AppState {
    pub config: AppConfig,
    /// `None` when DATABASE_URL is not configured (development only —
    /// production startup fails earlier without it).
    pub db: Option<PgPool>,
    /// Solana JSON-RPC client. `None` when SOLANA_RPC_URL is unset —
    /// on-chain endpoints return PROVIDER_UNAVAILABLE rather than fake data.
    pub solana_rpc: Option<SolanaRpc>,
    /// CoinGecko Demo client for token search. `None` when
    /// COINGECKO_DEMO_API_KEY is unset — endpoints return PROVIDER_UNAVAILABLE.
    pub coingecko: Option<CoinGeckoClient>,
    /// Shared HTTP client for outbound calls (JWKS, Supabase admin).
    pub http: reqwest::Client,
    /// Single-use wallet auth challenges (in-memory; single-instance MVP).
    pub challenges: ChallengeStore,
}

impl AppState {
    /// Convenience accessor for the shared outbound HTTP client.
    pub fn providers_http(&self) -> &reqwest::Client {
        &self.http
    }
}

use std::env;

/// Runtime configuration loaded from environment variables.
/// See docs/15_ENVIRONMENT_AND_DEPLOYMENT.md for the variable contract.
#[derive(Debug, Clone)]
pub struct AppConfig {
    pub app_env: String,
    pub host: String,
    pub port: u16,
    pub cors_allowed_origins: Vec<String>,
    /// Postgres connection string. Optional in development; required when
    /// `APP_ENV=production` (enforced in `from_env`).
    pub database_url: Option<String>,
    /// Global request timeout in milliseconds (default 30s).
    pub request_timeout_ms: u64,
    /// Solana JSON-RPC endpoint (Helius, public RPC, etc.). Optional —
    /// on-chain endpoints report PROVIDER_UNAVAILABLE when unset.
    /// Read from `SOLANA_RPC_HTTP_URL`; may contain an embedded API key —
    /// never log this value.
    pub solana_rpc_url: Option<String>,
    /// CoinGecko Demo API key for onchain endpoints (search, pools, OHLCV).
    /// Sent as `x-cg-demo-api-key` header — backend only, never logged.
    pub coingecko_demo_api_key: Option<String>,
    /// CoinGecko API base URL (default https://api.coingecko.com/api/v3).
    pub coingecko_base_url: String,
}

impl AppConfig {
    pub fn from_env() -> anyhow::Result<Self> {
        let app_env = env::var("APP_ENV").unwrap_or_else(|_| "development".to_string());
        let database_url = env::var("DATABASE_URL")
            .ok()
            .map(|u| u.trim().to_string())
            .filter(|u| !u.is_empty());

        if app_env == "production" && database_url.is_none() {
            anyhow::bail!("DATABASE_URL is required when APP_ENV=production");
        }

        Ok(Self {
            app_env,
            host: env::var("API_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            port: env::var("API_PORT")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap_or(8080),
            cors_allowed_origins: env::var("CORS_ALLOWED_ORIGINS")
                .unwrap_or_else(|_| "http://localhost:3000".to_string())
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect(),
            database_url,
            request_timeout_ms: env::var("REQUEST_TIMEOUT_MS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(30_000),
            solana_rpc_url: env::var("SOLANA_RPC_HTTP_URL")
                .ok()
                .map(|u| u.trim().to_string())
                .filter(|u| !u.is_empty()),
            coingecko_demo_api_key: env::var("COINGECKO_DEMO_API_KEY")
                .ok()
                .map(|k| k.trim().to_string())
                .filter(|k| !k.is_empty()),
            coingecko_base_url: env::var("COINGECKO_BASE_URL")
                .ok()
                .map(|u| u.trim().to_string())
                .filter(|u| !u.is_empty())
                .unwrap_or_else(|| "https://api.coingecko.com/api/v3".to_string()),
        })
    }
}

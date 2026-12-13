use std::net::SocketAddr;

use anyhow::Context;
use swapwise_api::app;
use swapwise_api::config::AppConfig;
use swapwise_api::db;
use swapwise_api::state::AppState;
use tracing_subscriber::EnvFilter;

const USAGE: &str = "swapwise-api [--migrate]\n\n  --migrate  Apply pending database migrations and exit (does not start the server).";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load env: API-specific file first (more specific wins because dotenvy
    // does not override already-set variables), then the repo-root .env.
    dotenvy::from_filename("services/api/.env").ok();
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{USAGE}");
        return Ok(());
    }
    if args.iter().any(|a| a == "--migrate") {
        return run_migrate_command().await;
    }
    if let Some(unknown) = args.first() {
        anyhow::bail!("unknown argument '{unknown}'\n{USAGE}");
    }

    let config = AppConfig::from_env()?;
    let pool = match &config.database_url {
        Some(url) => {
            let pool = db::create_pool(url).context("failed to create database pool")?;
            if config.app_env != "production" {
                db::run_migrations(&pool)
                    .await
                    .context("failed to run database migrations")?;
                tracing::info!("database migrations applied");
            }
            Some(pool)
        }
        None => {
            tracing::warn!("DATABASE_URL not set — database features disabled");
            None
        }
    };

    let app_state = AppState {
        config: config.clone(),
        db: pool.clone(),
        solana_rpc: config
            .solana_rpc_url
            .as_ref()
            .map(|url| swapwise_api::providers::solana_rpc::SolanaRpc::new(url.clone())),
        coingecko: config.coingecko_demo_api_key.as_ref().map(|key| {
            swapwise_api::providers::coingecko::CoinGeckoClient::new(
                config.coingecko_base_url.clone(),
                key.clone(),
            )
        }),
        http: reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(15))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new()),
        challenges: swapwise_api::auth::wallet::ChallengeStore::new(),
    };
    let app = app::build_router(app_state);

    let addr: SocketAddr = format!("{}:{}", config.host, config.port).parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(%addr, env = %config.app_env, "swapwise-api listening");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    if let Some(pool) = pool {
        pool.close().await;
    }
    Ok(())
}

/// `cargo run -- --migrate`: apply pending migrations and exit.
/// Requires DATABASE_URL in any environment. Connects eagerly so connection
/// failures are reported before any migration runs.
async fn run_migrate_command() -> anyhow::Result<()> {
    dotenvy::from_filename("services/api/.env").ok();
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")
        .ok()
        .map(|u| u.trim().to_string())
        .filter(|u| !u.is_empty())
        .context("DATABASE_URL is required for --migrate")?;

    let pool = db::connect_pool(&database_url)
        .await
        .context("failed to connect to database")?;

    db::run_migrations(&pool)
        .await
        .context("failed to apply migrations")?;

    let applied = db::applied_migration_count(&pool).await.unwrap_or(0);
    println!("database migrations applied successfully ({applied} total applied)");

    pool.close().await;
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install ctrl-c handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    tracing::info!("shutdown signal received");
}

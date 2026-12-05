use std::str::FromStr;
use std::time::Duration;

use sqlx::migrate::MigrateError;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions, PgSslMode};
use sqlx::{PgPool, Row};

const ACQUIRE_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_CONNECTIONS: u32 = 10;

/// Builds TLS-enforced Postgres connect options from a database URL.
/// Credentials are never logged by callers — pass the URL through, do not
/// print it.
pub fn connect_options(database_url: &str) -> Result<PgConnectOptions, sqlx::Error> {
    PgConnectOptions::from_str(database_url).map(|o| o.ssl_mode(PgSslMode::Require))
}

/// Creates a connection pool without eagerly connecting, so the API can boot
/// and report database state truthfully via /ready.
pub fn create_pool(database_url: &str) -> Result<PgPool, sqlx::Error> {
    let options = connect_options(database_url)?;
    Ok(PgPoolOptions::new()
        .max_connections(MAX_CONNECTIONS)
        .acquire_timeout(ACQUIRE_TIMEOUT)
        .connect_lazy_with(options))
}

/// Eagerly connects a pool — used by the standalone `--migrate` command and
/// tests that need guaranteed connectivity.
pub async fn connect_pool(database_url: &str) -> Result<PgPool, sqlx::Error> {
    let options = connect_options(database_url)?;
    PgPoolOptions::new()
        .max_connections(MAX_CONNECTIONS)
        .acquire_timeout(ACQUIRE_TIMEOUT)
        .connect_with(options)
        .await
}

/// Liveness probe: `SELECT 1` through the pool.
pub async fn ping(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT 1").fetch_one(pool).await.map(|_| ())
}

/// Applies pending migrations from supabase/migrations.
pub async fn run_migrations(pool: &PgPool) -> Result<(), MigrateError> {
    sqlx::migrate!("../../supabase/migrations").run(pool).await
}

/// Counts applied migrations — used by `--migrate` output.
pub async fn applied_migration_count(pool: &PgPool) -> Result<u64, sqlx::Error> {
    let row =
        sqlx::query("SELECT count(*)::bigint AS n FROM _sqlx_migrations WHERE success = true")
            .fetch_one(pool)
            .await?;
    Ok(row.try_get::<i64, _>("n").unwrap_or(0) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connect_options_enforces_tls() {
        let opts = connect_options("postgres://user:pass@localhost:5432/db").unwrap();
        assert!(matches!(opts.get_ssl_mode(), PgSslMode::Require));
    }

    #[test]
    fn connect_options_rejects_invalid_url() {
        assert!(connect_options("not-a-url").is_err());
    }
}

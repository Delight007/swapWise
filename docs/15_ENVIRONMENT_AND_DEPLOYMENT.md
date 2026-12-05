# Environment and Deployment

## 1. Local development

Recommended local services:
- Node.js LTS compatible with selected Next.js release.
- pnpm.
- Rust stable.
- PostgreSQL/Supabase development database.
- Solana RPC endpoint for the selected cluster.
- Provider API credentials.

Use `.env.example`; never commit actual `.env.local`.

## 2. Example environment variables

```dotenv
# Web
NEXT_PUBLIC_APP_URL=http://localhost:3000
NEXT_PUBLIC_API_BASE_URL=http://localhost:8080/api/v1

# API
APP_ENV=development
API_HOST=0.0.0.0
API_PORT=8080
DATABASE_URL=postgresql://USER:PASSWORD@HOST:5432/DB
CORS_ALLOWED_ORIGINS=http://localhost:3000

# Providers — backend only
COINGECKO_API_KEY=
COINGECKO_BASE_URL=
SOLANA_RPC_HTTP_URL=
SOLANA_RPC_WS_URL=
JUPITER_API_KEY=
JUPITER_BASE_URL=https://api.jup.ag

# Auth (only after auth design is approved)
AUTH_ISSUER=
AUTH_AUDIENCE=
AUTH_JWKS_URL=

# Observability
RUST_LOG=info
```

These names are proposed conventions. Confirm exact provider base URLs and auth variables during implementation. Do not expose provider keys with `NEXT_PUBLIC_`.

## 3. Local scripts

Root scripts should provide clear commands such as:
- `pnpm dev`
- `pnpm build`
- `pnpm lint`
- `pnpm typecheck`
- `pnpm test`
- `pnpm test:e2e`
- `pnpm db:migrate`
- `pnpm db:status`

Rust:
- `cargo fmt --check`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo test`

Exact scripts are finalised after repository creation.

## 4. Deployment

### Frontend
Deploy Next.js to Vercel or compatible host. Configure app URL and API base URL.

### Backend
Deploy Rust API to a host supporting long-running processes, outbound provider requests and persistent WebSocket connections if realtime is enabled.

### Database
Use Supabase PostgreSQL. Configure network access, SSL and backups.

### Domain and TLS
Use HTTPS for app/API and WSS for realtime.

## 5. Operations

- Health and readiness endpoints.
- Structured logs.
- Error monitoring.
- Provider latency/error dashboards.
- Database backup/restore plan.
- Rate-limit monitoring.
- Secret rotation.
- Separate staging and production.
- Deployment rollback plan.

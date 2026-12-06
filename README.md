# SwapWise

**Understand before you swap.**

SwapWise is a Solana-focused token investigation and transaction-intelligence web application. It helps users verify token identity, inspect security and market data, evaluate a specific swap via a Jupiter quote, and read one consolidated evidence-based report — before deciding what to do.

SwapWise is **not** a trading bot, portfolio tracker, or execution tool. The initial release is quote-only: no swap execution, no custody, no seed phrases or private keys, and no composite "safety score" without an approved methodology.

## Documentation

The product and engineering source of truth lives in [`docs/`](docs/):

- `00_START_HERE.md` — pack overview and non-negotiable principles
- `01_PRODUCT_REQUIREMENTS.md` — PRD, user journeys, functional requirements
- `02_SYSTEM_ARCHITECTURE.md` — system boundaries and architectural decisions
- `03_FRONTEND_ARCHITECTURE.md` — Next.js structure and frontend rules
- `04_UI_UX_DESIGN_SYSTEM.md` — brand, palette, typography
- `05_COMPONENT_CATALOG.md` — component decomposition
- `06_BACKEND_ARCHITECTURE.md` — Rust/Axum module design
- `07_DATA_MODEL_AND_DATABASE.md` — PostgreSQL schema and rules
- `08_API_CONTRACTS.md` — `/api/v1` endpoint contracts
- `09_MARKET_DATA_AND_ANALYSIS.md` — providers, validation, deterministic analysis
- `10_REALTIME_AND_WEBSOCKETS.md` — streaming architecture
- `11_SECURITY_PRIVACY_AND_WALLET.md` — security and wallet boundaries
- `12_TESTING_QA_AND_ACCEPTANCE.md` — test strategy and release gates
- `13_IMPLEMENTATION_ROADMAP.md` — phased delivery plan
- `14_DEVIN_MASTER_INSTRUCTIONS.md` — agent operating rules
- `15_ENVIRONMENT_AND_DEPLOYMENT.md` — environment and deployment
- `16_OPEN_DECISIONS_AND_ASSUMPTIONS.md` — decisions and provider verification register
- `17_OFFICIAL_REFERENCES.md` — official documentation links
- `18_TAILWIND_CSS_V4_IMPLEMENTATION.md` — mandatory Tailwind CSS v4 standard

## Planned stack

- **Web:** Next.js (App Router), React, TypeScript strict, Tailwind CSS v4, TanStack React Query, Axios, Zustand, React Hook Form + Zod, Lightweight Charts, Recharts, Lucide, Sonner
- **API:** Rust, Axum, Tokio, SQLx, Serde
- **Database:** Supabase PostgreSQL
- **Providers:** CoinGecko (market data), Solana RPC (on-chain verification), Jupiter (swap quotes)

## Status

Phase 1 in progress. Phase 1.1 (monorepo foundation) complete: pnpm workspace + Turborepo, Next.js app with Tailwind CSS v4 tokens, Rust Axum API skeleton with `/health` and `/ready`, shared API contracts package. See `docs/13_IMPLEMENTATION_ROADMAP.md` and `docs/19_PROVIDER_VERIFICATION.md`.

## Repository layout

```text
apps/web/               Next.js App Router frontend (Tailwind CSS v4)
services/api/           Rust Axum backend API
packages/api-contracts/ Shared serialisable API types (TS)
packages/shared-config/ Shared tsconfig base
supabase/migrations/    PostgreSQL migrations (added with persistence work)
scripts/                Developer helper scripts
docs/                   Product & engineering documentation pack
```

## Development

Prerequisites: Node.js >= 20.9 (pinned to `26.14.0` in `.nvmrc`), pnpm >= 10, Rust stable (pinned via `services/api/rust-toolchain.toml`).

**Node.js in this environment:** a user-local Node 26.14.0 LTS is installed at `~/tools/node` (no sudo required). To use it in any shell:

```bash
export PATH="$HOME/tools/node/bin:$PATH"
```

`scripts/dev.sh` locates this install (or nvm/fnm/mise equivalents) automatically, so `bash scripts/dev.sh` works without modifying your shell profile. If you use nvm/fnm/mise instead, `nvm use` / the matching version file will also work.

```bash
pnpm install          # install all workspace dependencies
pnpm dev              # run all apps with live reload (turbo)
pnpm build            # production build
pnpm typecheck        # TypeScript checks across workspaces
pnpm api:dev          # run only the Rust API (cargo run)
pnpm api:check        # cargo fmt --check + clippy -D warnings + test
bash scripts/dev.sh   # web + API together
```

Environment: copy `.env.example` values into local env files as needed. Provider API keys are backend-only and must never be exposed to the frontend or committed.

### Database (Supabase PostgreSQL)

- `DATABASE_URL` — optional in development, **required when `APP_ENV=production`** (API refuses to start without it).
- Recommended: Supabase **Session Pooler** (port 5432). TLS is enforced by the application.
- SQLx is the **sole migration executor** — do not run Supabase CLI migrations against the same database. Migrations live in `supabase/migrations/` (see its README for conventions).
- Apply migrations explicitly (required in production):

  ```bash
  pnpm db:migrate    # = cargo run --manifest-path services/api/Cargo.toml -- --migrate
  ```

  In development the API applies pending migrations automatically at startup.

- `GET /ready` reports database state: `skipped` (no `DATABASE_URL`), `ok`, or `unavailable` (HTTP 503 when a configured database cannot be reached).

## Development rules (summary)

- One approved feature at a time; test, document, and get approval before proceeding.
- Every finding carries source, timestamp, status and method. Missing data is never shown as zero or "safe."
- Provider API keys live only in backend secret storage — never in the frontend.
- No real secrets in this repository. See `.env.example` for the variable contract.

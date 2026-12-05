# System Architecture

## 1. Architecture principles

1. Frontend never owns provider secrets.
2. Rust backend is the source of truth for business rules and analysis.
3. Provider adapters isolate external APIs from product logic.
4. Every market/security datum carries provenance and observation time.
5. Deterministic analysis is reproducible and unit-testable.
6. Realtime is an enhancement, not a dependency for core investigations.
7. No custom on-chain program is required for initial functionality.
8. API contracts are versioned and shared with frontend types.
9. Persist only data with a defined product purpose and retention policy.
10. Fail visibly and safely when data is missing, stale or conflicting.

## 2. High-level context

```text
Browser
  |
  | HTTPS REST / WSS
  v
Next.js Web Application
  |
  | REST API + WebSocket client
  v
Rust Axum API
  |-- Application services
  |-- Data validation pipeline
  |-- Deterministic intelligence engines
  |-- Realtime manager
  |-- Repositories
  |
  +--> CoinGecko API / eligible streams
  +--> Solana RPC / WebSocket PubSub
  +--> Jupiter Swap API V2
  |
  +--> Supabase PostgreSQL
```

## 3. Monorepo

Recommended starting structure:

```text
swapwise/
├── apps/
│   └── web/
├── services/
│   └── api/
├── packages/
│   ├── api-contracts/
│   └── shared-config/
├── supabase/
│   └── migrations/
├── docs/
├── scripts/
├── .env.example
├── pnpm-workspace.yaml
├── package.json
├── turbo.json
└── README.md
```

Do not create `programs/` or an Anchor workspace in the initial repository. Add it only if an approved requirement introduces a custom on-chain program.

## 4. Backend request path

For an investigation:
1. Axum route authenticates/rate-limits request as applicable.
2. DTO validation checks mint address and options.
3. Investigation service orchestrates provider adapters.
4. Provider adapters retrieve raw data.
5. Pipeline normalises and validates each observation.
6. Intelligence modules calculate findings.
7. Report assembler builds a versioned report.
8. Repository persists the report when requested/allowed.
9. API returns typed response.

No route handler should contain provider parsing or risk calculation logic.

## 5. Provider adapter boundary

Define internal traits/interfaces for:
- Token market provider.
- Pool market provider.
- OHLCV provider.
- Trades provider.
- Solana account provider.
- Swap quote provider.
- Optional realtime market stream provider.

Provider response structs must be converted into internal domain models. Do not leak provider-specific JSON fields throughout the application.

## 6. Data provenance model

Every observation should include:
- `value`
- `unit` or denomination
- `source`
- `source_reference` where safe
- `observed_at`
- `fetched_at`
- `status`
- `confidence_class` (verified/calculated/estimated/unavailable/conflicting)
- `method_version` where calculated

Never compare prices from different pools/quote currencies without normalisation and explicit context.

## 7. Service boundaries

- TokenService: mint identity and token metadata.
- MarketDataService: price, pools, OHLCV, trades.
- SecurityInvestigationService: on-chain token properties and holder data.
- MarketAnalysisService: derived market indicators.
- QuoteService: Jupiter quote request/normalisation.
- InvestigationService: orchestration and report assembly.
- WatchlistService: user token tracking.
- HistoryService: persisted investigations.
- RealtimeService: subscriptions, broadcast and reconnect state.

## 8. Caching

Use bounded caches with explicit keys and TTLs. Suggested starting policy (must be tuned to provider limits):
- Immutable/slow-changing token metadata: longer TTL.
- Price and pool metrics: short TTL.
- OHLCV history: cache by pool/timeframe/range.
- Authority state: cache briefly, and refresh during investigation.
- Jupiter quotes: do not treat as reusable market truth; request fresh quote for user action.
- User-specific records: always key by authenticated user and never share publicly.

Cache invalidation must be explicit. Include source timestamps in responses.

## 9. Failure isolation

A failure in one provider should not erase unrelated valid findings. Return a partial report with section-level status:
- `complete`
- `partial`
- `unavailable`
- `conflicting`

Example: if holder data provider fails, mint authority checks may still be reported. The report must clearly show holder data unavailable.

## 10. Deployment topology

- Web: Vercel or compatible Next.js hosting.
- API: long-running Rust-compatible host.
- Database: Supabase PostgreSQL.
- Realtime: same API process initially if load is modest; separate worker/service later if required.
- TLS for HTTPS and WSS.
- Separate development/staging/production secrets and databases.

## 11. Architecture decision records

### ADR-001: Rust backend
Chosen for explicit domain modelling, performance and existing project direction.

### ADR-002: No ML model in MVP
Deterministic calculations and rules are easier to validate, explain and test. ML is not required to meet core product goals.

### ADR-003: No Anchor program in MVP
The application reads Solana state and uses existing swap infrastructure. No custom on-chain state or protocol is required.

### ADR-004: Jupiter quote-only baseline
Quote evaluation is core. Execution adds wallet and transaction security complexity and remains separately gated.

### ADR-005: Provider-independent realtime
Do not couple product architecture to an unverified CoinGecko WebSocket entitlement. Define an adapter and verify provider capabilities before enabling streams.

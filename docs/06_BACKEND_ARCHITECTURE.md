# Backend Architecture — Rust and Axum

## 1. Runtime and libraries

- Rust stable toolchain, version pinned in `rust-toolchain.toml`.
- Axum for HTTP routing.
- Tokio for async runtime.
- Serde for serialization.
- SQLx for PostgreSQL access and compile-time/query validation where practical.
- `reqwest` for provider HTTP clients.
- `tracing` + `tracing-subscriber` for structured logs.
- `thiserror` or `anyhow` at appropriate boundaries.
- `tower` middleware for timeouts, tracing and limits.
- WebSocket support through Axum/Tokio when realtime is enabled.

Confirm compatible versions before implementation and commit lockfiles.

## 2. Suggested source tree

```text
services/api/
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
├── migrations/
└── src/
    ├── main.rs
    ├── app.rs
    ├── config/
    ├── routes/
    ├── dto/
    ├── domain/
    ├── providers/
    │   ├── coingecko/
    │   ├── solana/
    │   └── jupiter/
    ├── pipeline/
    ├── intelligence/
    │   ├── security/
    │   ├── market/
    │   ├── transaction/
    │   └── risk/
    ├── services/
    ├── repositories/
    ├── realtime/
    ├── auth/
    ├── middleware/
    ├── errors/
    └── utils/
```

## 3. Layer responsibilities

### Routes
Parse path/query/body, invoke service, map result to HTTP response. No business logic.

### DTO
Public request/response types. Validate user-controlled fields. Avoid exposing database structs directly.

### Domain
Provider-independent types and domain rules.

### Providers
External API and RPC adapters. Own HTTP request construction, authentication headers, response parsing and provider-specific errors.

### Pipeline
Normalise units and timestamps; validate source, identity, freshness, completeness and consistency.

### Intelligence
Pure or mostly pure deterministic functions. Input domain observations, output findings. No HTTP calls or database access inside calculation functions.

### Services
Orchestrate use cases across providers, analysis modules and repositories.

### Repositories
SQLx database operations. No provider API logic.

### Realtime
Manages upstream connections, subscriptions, client channels, reconnects and backpressure.

## 4. Error handling

Use a typed application error enum:
- Validation
- NotFound
- ProviderUnavailable
- ProviderRateLimited
- ProviderTimeout
- InvalidProviderResponse
- DataStale
- DataConflict
- Unauthorized
- Forbidden
- Database
- Internal

Map to stable API error codes. Do not leak raw provider credentials, full internal URLs containing secrets, SQL text or stack traces.

## 5. Provider clients

- One configured HTTP client per provider.
- Explicit connection and request timeouts.
- Bounded retry with exponential backoff and jitter for safe transient failures.
- Respect Retry-After and provider rate limits.
- Circuit-break or temporarily suppress repeated failing calls.
- Parse and validate response before domain conversion.
- Log provider, endpoint category, duration and status; never log secrets.

## 6. Deterministic intelligence

Implement pure functions where possible:
`evaluate_authorities(mint_state) -> Vec<Finding>`
`evaluate_extensions(extensions) -> Vec<Finding>`
`calculate_holder_concentration(holders) -> Result<Metric>`
`calculate_price_change(candles) -> Result<Metric>`
`calculate_liquidity_change(snapshots) -> Result<Metric>`
`evaluate_quote(quote, request_context) -> Vec<Finding>`

Every calculation needs:
- Formula definition.
- Units.
- Required inputs.
- Missing-data behaviour.
- Edge-case behaviour.
- Unit tests.
- Method/version identifier.

## 7. No score without approved methodology

Do not implement a weighted 0–100 score just because a mockup includes one. Initial report can use finding severity and section summaries. A composite score requires owner-approved weights, rationale, calibration examples and tests.

## 8. Observability

Use structured tracing spans with request ID and investigation ID. Track:
- Request latency.
- Provider latency/error/rate-limit count.
- Investigation completion/partial rate.
- Data freshness.
- Realtime connection count/reconnects.
- Database latency.
Do not log wallet signatures or sensitive user content unnecessarily.

# Implementation Roadmap

The roadmap is ordered by dependency, not by visual appeal. The owner can adjust priorities after reviewing scope and hackathon time remaining.

## Phase 0 — Repository and provider verification
- Inspect current repository (do not overwrite existing work).
- Confirm package managers and runtime versions.
- Verify CoinGecko hackathon account: endpoints, chain support, rate limits, WebSocket entitlement.
- Verify Jupiter API access/rate limits and current V2 contract.
- Select Solana RPC provider and confirm WebSocket support.
- Propose monorepo structure, dependency versions and setup commands.
- Owner approval required.

Acceptance: written environment/provider verification report and approved implementation plan.

## Phase 1 — Foundation
- Create pnpm workspace/Turbo only if justified.
- Create Next.js App Router web app.
- Create Rust Axum API.
- Connect PostgreSQL.
- Add health/readiness endpoints.
- Add shared contracts/OpenAPI.
- Add CI, formatting, linting and test scripts.

Acceptance: web app calls Rust health endpoint; API connects to database; CI passes.

## Phase 2 — Design system and app shell
- Implement CSS tokens and typography.
- Build responsive shell, navigation, buttons, inputs, cards, badges, tables, dialogs, tooltips and skeletons.
- Build public landing page.
- Build empty dashboard shell.

Acceptance: responsive, accessible component foundation; no fake production market data.

## Phase 3 — Token identity and search
- Mint validation.
- Solana account verification.
- Token program detection.
- Provider token/pool discovery.
- Duplicate symbol selection UX.

Acceptance: user can identify a real token by mint and select the correct pool.

## Phase 4 — Market data and charts
- CoinGecko provider adapter.
- Market overview.
- Pool metrics.
- OHLCV retrieval.
- Lightweight Charts and timeframe selector.
- Source/freshness UI.

Acceptance: real supported token data and charts display with provenance.

## Phase 5 — Security investigation
- Mint/freeze authority checks.
- Token-2022 extension detection.
- Holder provider integration if available.
- Data quality handling.
- Finding cards/evidence details.

Acceptance: reviewed fixture tests and real-token manual validation.

## Phase 6 — Market analysis and report
- Deterministic market calculations.
- Report assembly/versioning.
- Persist investigation and findings.
- Historical report display.

Acceptance: complete/partial reports behave correctly and preserve timestamps.

## Phase 7 — Jupiter quote intelligence
- Quote request and response adapter.
- Amount/decimal conversion.
- Route/price impact/fee presentation.
- Quote refresh and stale handling.

Acceptance: real quote for supported pair/amount, clear limitations and no execution.

## Phase 8 — User features
- Authentication.
- Watchlists.
- Investigation history.
- Save/re-run report.
- User-specific data protection tests.

Acceptance: all user records scoped correctly.

## Phase 9 — Realtime
- Provider capability proof.
- Realtime adapter.
- Shared subscription manager.
- Frontend WebSocket client.
- Live price/trade/candle updates.
- Reconnect/resnapshot.

Acceptance: graceful fallback and truthful connection status.

## Phase 10 — Optional execution
Only after explicit owner approval. Complete wallet and transaction security review first.

## Phase 11 — Hardening and submission
- Performance and rate-limit review.
- Accessibility and responsive QA.
- Security checks.
- Production deployment.
- README and setup docs.
- Demo script/video.
- Public repository review.

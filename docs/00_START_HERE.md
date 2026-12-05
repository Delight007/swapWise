# SwapWise Development Documentation Pack

**Product:** SwapWise  
**Positioning:** Understand before you swap.  
**Initial network:** Solana  
**Application type:** Responsive web application  
**Primary implementation:** Next.js + TypeScript frontend, Rust + Axum backend, PostgreSQL database.

## Why this pack exists

This pack is the product and engineering source of truth for the implementation team and Devin. Read it in order. Do not begin feature implementation until the owner has reviewed the proposed repository plan and approved Phase 0.

## Document index

1. `01_PRODUCT_REQUIREMENTS.md` — product vision, problem, users, scope, requirements and acceptance criteria.
2. `02_SYSTEM_ARCHITECTURE.md` — system boundaries, architecture, data flows, deployment and architectural decisions.
3. `03_FRONTEND_ARCHITECTURE.md` — Next.js structure, routes, state, feature modules and frontend rules.
4. `04_UI_UX_DESIGN_SYSTEM.md` — brand, palette, typography, Tailwind CSS v4 tokens, responsive rules and interaction patterns.
5. `05_COMPONENT_CATALOG.md` — page-by-page component decomposition and component contracts.
6. `06_BACKEND_ARCHITECTURE.md` — Rust/Axum modules, services, provider adapters, error handling and background work.
7. `07_DATA_MODEL_AND_DATABASE.md` — PostgreSQL entities, relationships, indexes, retention and migration guidance.
8. `08_API_CONTRACTS.md` — endpoint conventions, request/response examples and error envelope.
9. `09_MARKET_DATA_AND_ANALYSIS.md` — data sources, validation, security checks, market calculations and risk methodology.
10. `10_REALTIME_AND_WEBSOCKETS.md` — streaming architecture, subscriptions, fallback and client behaviour.
11. `11_SECURITY_PRIVACY_AND_WALLET.md` — secrets, authentication, wallet boundaries and transaction safety.
12. `12_TESTING_QA_AND_ACCEPTANCE.md` — test strategy, QA workflow and release gates.
13. `13_IMPLEMENTATION_ROADMAP.md` — phased delivery and dependency order.
14. `14_DEVIN_MASTER_INSTRUCTIONS.md` — strict AI coding-agent operating rules.
15. `15_ENVIRONMENT_AND_DEPLOYMENT.md` — environment variables, local setup, deployment and operations.
16. `16_OPEN_DECISIONS_AND_ASSUMPTIONS.md` — decisions requiring owner approval and items requiring provider verification.
17. `18_TAILWIND_CSS_V4_IMPLEMENTATION.md` — mandatory Tailwind CSS v4 setup, theme tokens, component styling rules and Devin checklist.

## Non-negotiable product principles

- SwapWise is a token investigation and transaction-intelligence product, not a trading bot.
- The core analysis engine is deterministic and evidence-based. Do not train or add an ML model for the initial release.
- AI-generated explanations are optional and are not allowed to invent or calculate findings.
- Never present stale, missing, conflicting or estimated data as verified current fact.
- Never imply that a token is safe or that a swap is guaranteed.
- No custom Anchor program is required for the initial product. Do not create one unless a later approved requirement genuinely needs on-chain program logic.
- No seed phrase or private key may ever be requested, transmitted to, or stored by SwapWise.
- External provider access, plan limits, supported chains, endpoints and WebSocket entitlements must be verified against the actual hackathon account before implementation.
- No fake market data in production. Clearly labelled fixtures are allowed only in tests, storybook-style previews or explicit demo mode.
- Implement one feature at a time, obtain approval, test it, update QA documentation, and only then proceed.

## Current product baseline

The user can:
- Discover or identify a Solana token using a mint address or supported search.
- View token and pool market information.
- View historical price/volume charts.
- Investigate supported token security and ownership indicators.
- Examine market behaviour and liquidity.
- Enter an intended swap amount and retrieve a Jupiter quote.
- Read one consolidated report with sources, timestamps, evidence, limitations and explanations.
- Optionally save investigations and watchlist tokens.
- Receive live price/trade/chart updates where the selected provider and account support them.

Actual swap execution is a separately gated feature. Quote-only functionality is the baseline until the owner approves execution and the security review is complete.

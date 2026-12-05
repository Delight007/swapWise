# Open Decisions, Assumptions and Verification Register

This document prevents Devin from treating unverified assumptions as settled requirements.

## 1. Decisions already established

- Product is SwapWise, a Solana token investigation and transaction-intelligence web app.
- Initial network: Solana.
- Frontend: Next.js, React, TypeScript, Tailwind.
- Frontend data: TanStack React Query + Axios.
- Zustand only for local UI state.
- Backend: Rust + Axum + Tokio + Serde.
- Database: Supabase PostgreSQL.
- Primary market provider: CoinGecko.
- On-chain verification: Solana RPC.
- Swap quote provider: Jupiter.
- Deterministic analysis; no custom ML model for MVP.
- No custom Anchor program for MVP.
- Responsive web application.
- Build in small approved features with QA after each.

## 2. Decisions requiring owner confirmation

1. Authentication provider and whether wallet-sign-in is included in MVP.
2. Whether anonymous users can run a limited number of investigations.
3. Whether first release is quote-only (recommended baseline) or includes swap execution.
4. Whether saved investigations are available to anonymous users or only authenticated users.
5. Final brand palette, fonts and logo.
6. Whether the dashboard includes broad market discovery or focuses on tracked Solana tokens.
7. Final risk severity thresholds and whether a composite score is needed at all.
8. Exact retention policy for market snapshots and reports.

## 3. Provider verification checklist

### CoinGecko
- Confirm hackathon API plan and key.
- Confirm Solana on-chain endpoints.
- Confirm token/pool search support.
- Confirm OHLCV availability and supported intervals.
- Confirm trades and holder endpoint availability.
- Confirm cache/update intervals.
- Confirm rate limits.
- Confirm WebSocket entitlement, supported streams and chain coverage.
- Record actual endpoint URLs and response schemas.

### Solana RPC
- Select provider.
- Confirm mainnet-beta HTTP endpoint.
- Confirm WebSocket endpoint.
- Confirm account and transaction method support.
- Confirm rate limits and subscription caps.
- Confirm commitment policy.
- Confirm archival/history availability if needed.

### Jupiter
- Confirm current Swap API V2 base URL and auth.
- Confirm `/order` quote behaviour without taker.
- Confirm response fields and units.
- Confirm rate limits and key requirement.
- Confirm `/execute` requirements only if execution is approved.

## 4. Important assumptions

- Market data is not guaranteed to be complete or perfectly current.
- Different pools can have different prices/liquidity.
- Holder data may be unavailable or provider-derived.
- A token can have risk even if checks do not detect it.
- A quote can change before execution.
- WebSocket access is not assumed until verified.
- Provider API schemas can change and must be tested against current docs.

## 5. Stop conditions

Devin must stop and ask the owner if:
- A required provider endpoint is not available.
- A feature requires a paid entitlement not confirmed.
- A risk threshold has no approved rationale.
- A custom program appears necessary.
- Transaction execution is proposed.
- A breaking architecture change is needed.
- Requirements conflict or a source cannot be verified.

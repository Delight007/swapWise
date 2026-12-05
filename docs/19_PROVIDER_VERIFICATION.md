# Provider Access Verification — Phase 0

**Date:** 2026-12-05 (updated after owner review)
**Status:** Partial — live verification performed where credentials allowed; key-gated checks documented and pending keys.
**Rule:** No API keys or credentials appear in this document or in logs.

## Verification status legend

Each provider capability below is classified as:

- **VERIFIED-AUTH** — authenticated connectivity tested live with a real key and response inspected.
- **VERIFIED-PUBLIC** — functionality verified live without authentication (public/keyless endpoints or public RPC).
- **DOCS-ONLY** — endpoint/contract confirmed from official documentation; authenticated access not yet tested.
- **UNVERIFIED** — capability assumed or pending; must not be treated as available.
- **UNAVAILABLE-FREE** — confirmed or strongly evidenced to require a paid plan; blocked pending owner approval.

Current credential state: **no provider API keys have been issued yet**. Therefore no capability in this document is VERIFIED-AUTH at this time.

## 1. Jupiter Swap API V2 — VERIFIED-PUBLIC (quote-only, keyless)

Classification note: verified **without** an API key. Authenticated (`x-api-key`) connectivity is DOCS-ONLY until a key is issued and tested.

Live test executed against `https://api.jup.ag/swap/v2/order` (no `taker` param):

- Request: `inputMint=So11111111111111111111111111111111111111112` (WSOL), `outputMint=EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v` (USDC), `amount=100000000` (0.1 SOL).
- Result: **HTTP 200**, `transaction: null`, `router: "jupiterz"`, `mode: "ultra"`, `requestId` and `quoteId` present.
- Confirmed fields: `inAmount`, `outAmount`, `otherAmountThreshold`, `slippageBps`, `priceImpact` (percentage points), `priceImpactPct` (deprecated — must not be used), `routePlan[]`, `feeBps`, `platformFee`, `feeMint`, `inUsdValue`, `outUsdValue`, `swapUsdValue`, `gasless`, `guaranteedPrice`, `swapType`.
- Error shape verified: invalid `inputMint` → **HTTP 400** `{"error":"Invalid inputMint"}`.
- Observed latency ~9.7s on a cold keyless request; subsequent behaviour under an API key needs re-test.
- **Access:** keyless works at ~0.5 req/s — fine for verification, too slow for the app. A free Jupiter API key (`x-api-key` header) is required for development; rate limits for keyed free tier still need confirmation from the Jupiter portal.
- **Decision recorded:** quote-only usage approved; `/order` without `taker`. No `/execute`, no transaction building.

## 2. CoinGecko — PARTIALLY VERIFIED (Demo key required for most onchain endpoints)

**Mandatory configuration rule:** the CoinGecko **Demo API key is REQUIRED** in backend configuration (`COINGECKO_API_KEY` + `COINGECKO_BASE_URL=https://api.coingecko.com/api/v3`) for all onchain endpoints used by SwapWise (search, pools, OHLCV, trades). Keyless access is inconsistent and must not be relied upon. Until a key is issued, all CoinGecko onchain capabilities below are **DOCS-ONLY**; the two endpoints observed responding keyless are VERIFIED-PUBLIC but must still be accessed via the keyed client in production code.

### Keyless behaviour (tested live, no key)

| Endpoint | Result |
|---|---|
| `GET /api/v3/simple/price?ids=solana&vs_currencies=usd` | 200 ✅ |
| `GET /api/v3/onchain/networks/solana/tokens/{mint}` | **200 ✅** (returned real WSOL data: price, fdv, volume, top_pools refs) |
| `GET /api/v3/onchain/networks/solana/trending_pools` | 200 ✅ |
| `GET /api/v3/onchain/search/pools?query=...` | **401** — key required |
| `GET /api/v3/onchain/networks/solana/tokens/{mint}/pools` | **401** — key required |
| `GET /api/v3/onchain/networks/solana/pools/{pool}/ohlcv/minute` | **401** — key required |
| `GET /api/v3/onchain/networks/solana/pools/{pool}/trades` | **401** — key required |

Note: CoinGecko's own skill doc claims keyless cannot call `/onchain`, but live testing shows **two** onchain endpoints respond keyless. Treat keyless onchain access as unreliable/undocumented — the app must use a Demo API key (`x-cg-demo-api-key`).

### Plan gates confirmed from official docs

- **Demo (free key):** 10,000 credits/mo, 100 calls/min. Covers onchain token data/info, top pools by token, pool OHLCV (per-pool, 6-month window per call, `before_timestamp` paging, empty intervals skipped by default), pool trades, token price, search/pools, trending/new pools.
- **Analyst (~$129/mo):** required for token-level OHLCV by mint, `top_holders` (Beta; max 40 holders on Solana; includes `wallet_tag` entity labels), `holders_chart`, megafilter.
- **Basic (~$35/mo):** required for WebSocket (beta; 5 connections, 100 subs/channel/socket, 0.1 credit/msg; channels C1/G1/G2/G3/G5) and webhooks.
- Pool OHLCV on Demo satisfies the per-pool chart requirement (FR-004) since the product design already includes a pool selector.

### Pending

- Demo API key needed to verify authenticated response schemas for search/pools/OHLCV/trades.
- Owner action: create free Demo key at coingecko.com/en/api → provide via secure channel (never in chat/repo).

## 3. Solana RPC — PARTIALLY VERIFIED

### Public RPC (api.mainnet-beta.solana.com) — VERIFIED-PUBLIC

`getAccountInfo` with `encoding: "jsonParsed"` on a mint account returns everything FR-005 needs:

- `value.owner` → token program (`TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA` = legacy SPL Token; `TokenzQd...` = Token-2022).
- `value.data.parsed.info` → `mintAuthority`, `freezeAuthority`, `decimals`, `supply`, `isInitialized`.
- Verified on WSOL mint (`So111...112`): both authorities `null` (revoked), decimals 9.
- Context includes `apiVersion` and `slot` — usable for freshness/observed-at semantics.

This validates the parsing approach; production will use Helius (adapter-isolated).

### Helius — endpoint reachable; authenticated access UNVERIFIED (DOCS-ONLY until key tested)

`mainnet.helius-rpc.com` responds but returns HTTP 401 without a key. **Helius must not be described as authenticated/verified until a real API key has been tested.** All Helius capabilities below are DOCS-ONLY.

- `https://mainnet.helius-rpc.com/` responds (HTTP 401 without key) — endpoint live.
- Plan gates from docs: Free $0 (1M credits/mo, 10 RPC req/s, 2 DAS req/s); Developer $49/mo (10M credits, 50/10 req/s); Business $499/mo.
- Credit costs: standard RPC 1 credit; `getProgramAccounts` 10 credits; DAS API 10 credits/call; Parsed Events 10 credits/req.
- LaserStream WSS (standard Solana methods) included on all plans — relevant for Phase 9 realtime.
- DAS `getAsset`/`getAssetBatch` available for mint metadata incl. Token-2022 — to be verified with key.
- **Pending:** Helius API key (free signup) needed to verify `getAccountInfo`, `getAsset`, WS connect.

## 4. Birdeye — UNVERIFIED (key required; paid tier likely needed)

All Birdeye capabilities are DOCS-ONLY/UNVERIFIED until a Standard key is issued and holder endpoints are tested. Holder distribution is tentatively **UNAVAILABLE-FREE** pending that test — do not build features assuming it works.

- `https://public-api.birdeye.so/` reachable (301 → docs host).
- Standard (free) tier: 30,000 compute units/mo, **1 rps**, "limited" data access — docs mark holder endpoints as "Lite" accessibility ($39/mo), i.e. **likely NOT on Standard**. Must be verified empirically with a key before purchase.
- Holder endpoints of interest (from docs):
  - `GET /v1/holder/distribution` — supply-share bands; `mode=top`/`mode=percent`; 30 CU/request.
  - `GET /defi/v3/token/holder` — top holders; `mode=token_account` or `mode=wallet`; returns `amount`, `ui_amount`, `amountUsd`, `holdAvgPrice`, trade stats; paginated.
- Lite plan: $39/mo, 2.5M CU, 15 rps, "most APIs".
- **Pending:** Birdeye API key (free Standard signup) to test whether holder endpoints respond on Standard and capture real response shape.

## 5. Recorded rate limits (for backend client config)

| Provider | Verified/expected limit | Source |
|---|---|---|
| Jupiter `/order` keyless | ~0.5 req/s | Official docs |
| CoinGecko Demo | 100 calls/min, 10k credits/mo | Official docs |
| CoinGecko Basic | 300/min, 100k credits | Official docs |
| CoinGecko WS (Basic+) | 5 connections, 100 subs/channel/socket | Official docs |
| Solana public RPC | ~IP-based, undocumented; not for production | Observed |
| Helius Free | 10 RPC req/s, 2 DAS req/s, 1M credits/mo | Official docs |
| Birdeye Standard | 1 rps account-wide, 30k CU/mo | Official docs |

## 6. Access blockers requiring owner action

1. **CoinGecko Demo API key** — free; needed for authenticated onchain endpoints.
2. **Jupiter API key** — free; needed for usable quote rate limits.
3. **Helius API key** — free; needed for RPC/DAS/WS verification.
4. **Birdeye API key** — free Standard tier; needed to test holder-endpoint accessibility before any purchase.

Provide keys via a local `.env` file (gitignored) or the secrets mechanism — never in chat or committed files.

## 7. Architecture notes confirmed by verification

- Provider adapter abstraction is justified: CoinGecko keyless behaviour is inconsistent; all provider calls must go through backend adapters with typed errors (`ProviderRateLimited`, `ProviderUnavailable`, etc.).
- `otherAmountThreshold` gives min-output-after-slippage directly from Jupiter — satisfies FR-007's "only when the API returns" clause.
- `getAccountInfo`+`jsonParsed` covers mint/freeze authority, decimals, supply, and program-owner detection — no paid RPC feature needed for core security checks.
- Holder concentration remains the only capability with no free-tier path; Birdeye Standard test will determine if $0 suffices or Lite ($39) is required.

/**
 * SwapWise API contracts — serialisable public types shared between the
 * Next.js frontend and the Rust Axum backend.
 *
 * Rules (docs/08_API_CONTRACTS.md):
 * - Types only. No business logic, no provider-specific fields.
 * - Token amounts are raw base units as decimal strings (never JS numbers).
 * - Every externally sourced datum carries provenance metadata.
 */

// ---------------------------------------------------------------------------
// Common primitives
// ---------------------------------------------------------------------------

/** Solana mint address (base58, 32–44 chars). Validated server-side too. */
export type MintAddress = string;

/** Solana network identifier. Initial release supports `solana` only. */
export type Network = "solana";

/** Data-quality classification (docs/09_MARKET_DATA_AND_ANALYSIS.md §2). */
export type DataQualityStatus =
  "verified" | "calculated" | "estimated" | "unavailable" | "stale" | "conflicting";

/** Section-level completeness status for partial reports. */
export type SectionStatus = "complete" | "partial" | "unavailable" | "conflicting";

/** UTC RFC 3339 timestamp. */
export type Timestamp = string;

/** Raw token amount in base units, as a decimal string. */
export type RawAmount = string;

// ---------------------------------------------------------------------------
// Provenance — every external observation must carry this (docs/02 §6)
// ---------------------------------------------------------------------------

export interface Provenance {
  /** e.g. "coingecko", "solana_rpc", "jupiter", "birdeye" */
  source: string;
  /** Safe reference (endpoint category / pool address), never secrets. */
  sourceReference?: string;
  /** When the underlying data was observed at the source. */
  observedAt: Timestamp;
  /** When SwapWise fetched it. */
  fetchedAt: Timestamp;
  status: DataQualityStatus;
  /** Present when status === "calculated". */
  methodVersion?: string;
}

// ---------------------------------------------------------------------------
// Error envelope (docs/08 §2)
// ---------------------------------------------------------------------------

/**
 * Canonical API error codes. The registry lives in `error-codes.json` at the
 * package root; `tests/contracts.test.ts` asserts this list matches it, and
 * the Rust backend validates its ErrorCode set against the same file.
 */
export const ERROR_CODES = [
  "VALIDATION_ERROR",
  "NOT_FOUND",
  "PROVIDER_UNAVAILABLE",
  "PROVIDER_RATE_LIMITED",
  "PROVIDER_TIMEOUT",
  "INVALID_PROVIDER_RESPONSE",
  "DATA_STALE",
  "DATA_CONFLICT",
  "UNAUTHORIZED",
  "FORBIDDEN",
  "DATABASE_ERROR",
  "REQUEST_TIMEOUT",
  "INTERNAL_ERROR",
] as const;

export type ApiErrorCode = (typeof ERROR_CODES)[number];

export interface ApiError {
  code: ApiErrorCode;
  message: string;
  requestId: string;
  retryable: boolean;
  details?: unknown;
}

export interface ApiErrorEnvelope {
  error: ApiError;
}

// ---------------------------------------------------------------------------
// Health
// ---------------------------------------------------------------------------

export interface HealthResponse {
  status: "ok";
  service: "swapwise-api";
  version: string;
  timestamp: Timestamp;
}

export interface ReadinessResponse {
  status: "ready" | "degraded";
  checks: Record<string, "ok" | "fail" | "skipped">;
  timestamp: Timestamp;
}

// ---------------------------------------------------------------------------
// Investigation contracts (docs/08 §4–§5) — shapes reserved for Phase 3+
// ---------------------------------------------------------------------------

export interface CreateInvestigationRequest {
  network: Network;
  mintAddress: MintAddress;
  poolAddress?: string | null;
  includeMarket: boolean;
  includeSecurity: boolean;
  transaction?: TransactionContext | null;
}

export interface TransactionContext {
  inputMint: MintAddress;
  outputMint: MintAddress;
  /** Raw base units as string. */
  amountRaw: RawAmount;
  amountDecimals: number;
}

export type FindingCategory = "security" | "market" | "transaction";
export type FindingSeverity = "info" | "warning" | "critical";

export interface Finding {
  code: string;
  category: FindingCategory;
  severity: FindingSeverity;
  status: DataQualityStatus;
  title: string;
  summary: string;
  evidence: Record<string, unknown>;
  source: string;
  observedAt: Timestamp;
  methodVersion?: string;
}

export interface InvestigationReport {
  id: string;
  reportVersion: number;
  status: SectionStatus;
  token: {
    network: Network;
    mintAddress: MintAddress;
    name: string | null;
    symbol: string | null;
    tokenProgram: string;
  };
  dataQuality: {
    overall: SectionStatus;
    sections: Record<string, SectionStatus>;
  };
  findings: Finding[];
  createdAt: Timestamp;
}

// ---------------------------------------------------------------------------
// Quote contracts (docs/08 §6) — shapes reserved for Phase 7
// ---------------------------------------------------------------------------

export interface QuoteRequest {
  network: Network;
  inputMint: MintAddress;
  outputMint: MintAddress;
  amountRaw: RawAmount;
  inputDecimals: number;
}

export interface QuoteResponse {
  inputMint: MintAddress;
  outputMint: MintAddress;
  inAmount: RawAmount;
  outAmount: RawAmount;
  /** Minimum output after slippage, when returned by provider. */
  otherAmountThreshold?: RawAmount;
  slippageBps?: number;
  /** Price impact in percentage points (e.g. -0.1 = -0.1%). */
  priceImpact?: number;
  routeSummary?: unknown;
  feeBps?: number;
  provider: string;
  quotedAt: Timestamp;
  provenance: Provenance;
}

// ---------------------------------------------------------------------------
// Token identity — GET /api/v1/tokens/{mint}/identity (Phase 3)
// Mirrors services/api/src/dto/token.rs exactly.
// ---------------------------------------------------------------------------

/** What the chain contains at a mint address. */
export type MintClassification =
  "missing" | "not-a-token-mint" | "spl-token-mint" | "token-2022-mint";

export type TokenProgram = "spl-token" | "token-2022";

export interface TokenIdentityResponse {
  mint: MintAddress;
  classification: MintClassification;
  /** Present only for supported token mints. */
  tokenProgram: TokenProgram | null;
  decimals: number | null;
  /** Raw supply in base units as a decimal string — never a number. */
  supply: RawAmount | null;
  mintAuthority: string | null;
  freezeAuthority: string | null;
  isInitialized: boolean | null;
  /** The account's actual owner program id. */
  ownerProgram: string | null;
  source: string;
  observedAt: Timestamp;
  quality: DataQualityStatus;
}

// ---------------------------------------------------------------------------
// Token search — GET /api/v1/tokens/search (Phase 3.3)
// Candidates only — NOT verified identities. Page 1, ≤20 pools, not exhaustive.
// ---------------------------------------------------------------------------

export interface SearchPool {
  /** Pool account address — never the token mint. */
  poolAddress: string | null;
  dexId: string | null;
  liquidityUsd: number | null;
}

export interface TokenSearchCandidate {
  mint: MintAddress;
  name: string | null;
  symbol: string | null;
  network: "solana";
  pools: SearchPool[];
  iconUrl: string | null;
  source: "coingecko";
  quality: "estimated";
}

export interface TokenSearchResponse {
  query: string;
  resultCount: number;
  results: TokenSearchCandidate[];
  source: "coingecko";
  observedAt: Timestamp;
}

// ---------------------------------------------------------------------------
// Token pools — GET /api/v1/tokens/{mint}/pools (Phase 3.4)
// ---------------------------------------------------------------------------

export interface TokenPool {
  poolAddress: string | null;
  name: string | null;
  dexId: string | null;
  /** Provider-reported liquidity (CoinGecko reserve_in_usd). NOT verified. */
  liquidityUsd: number | null;
  quoteSymbol: string | null;
  quoteMint: string | null;
}

export interface TokenPoolsResponse {
  mint: MintAddress;
  pools: TokenPool[];
  /** Highest-liquidity pool — liquidity-based default, NOT a safety rec.
   *  Null when no pool reports liquidity → require explicit selection. */
  defaultPoolAddress: string | null;
  source: string;
  observedAt: Timestamp;
}

// ---------------------------------------------------------------------------
// Milestone 4 — market data, OHLCV, trades, risk evidence
// ---------------------------------------------------------------------------

export interface TokenMarketData {
  priceUsd: number | null;
  marketCapUsd: number | null;
  fdvUsd: number | null;
  volume24hUsd: number | null;
  priceChange24hPct: number | null;
  /** Liquidity of ONE pool only — not total token liquidity. */
  liquidityUsd: number | null;
  liquidityPoolAddress: string | null;
  athUsd: number | null;
  atlUsd: number | null;
}
export interface TokenMarketResponse extends TokenMarketData {
  mint: MintAddress;
  source: string;
  observedAt: Timestamp;
}

export interface Candle {
  t: number;
  o: number;
  h: number;
  l: number;
  c: number;
  v: number | null;
}
export interface OhlcvResponse {
  mint: MintAddress;
  poolAddress: string;
  range: string;
  granularity: string;
  quoteSymbol: string | null;
  quoteMint: string | null;
  candles: Candle[];
  source: string;
  observedAt: Timestamp;
}

export type TradeSide = "buy" | "sell";
export interface PoolTrade {
  side: TradeSide | null;
  priceUsd: number | null;
  amountUsd: number | null;
  txHash: string | null;
  blockTime: number | null;
  maker: string | null;
}
export interface TradesResponse {
  mint: MintAddress;
  poolAddress: string;
  trades: PoolTrade[];
  source: string;
  observedAt: Timestamp;
}

export type AuthorityStatus = "revoked" | "active" | "unknown";
export interface HolderConcentration {
  status: "calculated" | "unavailable";
  holderCount: number | null;
  top10Pct: number | null;
  method: string | null;
  truncated: boolean;
}
export interface TokenRiskResponse {
  mint: MintAddress;
  classification: MintClassification;
  mintAuthorityStatus: AuthorityStatus;
  freezeAuthorityStatus: AuthorityStatus;
  isInitialized: boolean | null;
  poolCount: number;
  reportedLiquidityAcrossReturnedPoolsUsd: number | null;
  holderConcentration: HolderConcentration;
  sources: string[];
  observedAt: Timestamp;
}

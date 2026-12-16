import axios, { AxiosError } from "axios";
import type {
  ApiErrorEnvelope,
  TokenIdentityResponse,
  TokenPoolsResponse,
  TokenSearchResponse,
} from "@swapwise/api-contracts";

/**
 * Backend API client. All market/provider data flows through the Rust API —
 * the browser never calls providers directly. Base path is same-origin
 * `/api/v1`, proxied to the Rust service by the Next.js rewrite in
 * next.config.ts (SWAPWISE_API_URL, default http://localhost:8080).
 */
const http = axios.create({
  baseURL: "/api/v1",
  timeout: 35_000,
  headers: { Accept: "application/json" },
});

/// Set by AuthProvider — the active bearer token (Supabase JWT or wallet JWT).
let authToken: string | null = null;
export function setAuthToken(token: string | null) {
  authToken = token;
}

http.interceptors.request.use((config) => {
  if (authToken) config.headers.Authorization = `Bearer ${authToken}`;
  return config;
});

export class ApiRequestError extends Error {
  constructor(
    public readonly status: number,
    public readonly code: string,
    message: string,
    public readonly retryable: boolean,
    public readonly requestId?: string,
  ) {
    super(message);
    this.name = "ApiRequestError";
  }
}

http.interceptors.response.use(
  (res) => res,
  (err: AxiosError<ApiErrorEnvelope>) => {
    const env = err.response?.data?.error;
    if (env) {
      return Promise.reject(
        new ApiRequestError(
          err.response!.status,
          env.code,
          env.message,
          env.retryable,
          env.requestId,
        ),
      );
    }
    return Promise.reject(
      new ApiRequestError(0, "NETWORK_ERROR", "Could not reach the SwapWise API.", true),
    );
  },
);

export async function searchTokens(q: string): Promise<TokenSearchResponse> {
  const { data } = await http.get<TokenSearchResponse>("/tokens/search", {
    params: { q },
  });
  return data;
}

export async function getTokenIdentity(mint: string): Promise<TokenIdentityResponse> {
  const { data } = await http.get<TokenIdentityResponse>(
    `/tokens/${encodeURIComponent(mint)}/identity`,
  );
  return data;
}

export async function getTokenPools(mint: string): Promise<TokenPoolsResponse> {
  const { data } = await http.get<TokenPoolsResponse>(`/tokens/${encodeURIComponent(mint)}/pools`);
  return data;
}

import type {
  OhlcvResponse,
  TokenMarketResponse,
  TokenRiskResponse,
  TradesResponse,
} from "@swapwise/api-contracts";

export async function getTokenMarket(mint: string, pool?: string): Promise<TokenMarketResponse> {
  const { data } = await http.get<TokenMarketResponse>(
    `/tokens/${encodeURIComponent(mint)}/market`,
    { params: pool ? { pool } : {} },
  );
  return data;
}
export async function getPoolOhlcv(mint: string, pool: string, range: string, before?: number) {
  const { data } = await http.get<OhlcvResponse>(
    `/tokens/${encodeURIComponent(mint)}/pools/${encodeURIComponent(pool)}/ohlcv`,
    { params: { range, ...(before ? { before } : {}) } },
  );
  return data;
}
export async function getPoolTrades(mint: string, pool: string, limit = 20) {
  const { data } = await http.get<TradesResponse>(
    `/tokens/${encodeURIComponent(mint)}/pools/${encodeURIComponent(pool)}/trades`,
    { params: { limit } },
  );
  return data;
}
export async function getTokenRisk(mint: string) {
  const { data } = await http.get<TokenRiskResponse>(`/tokens/${encodeURIComponent(mint)}/risk`);
  return data;
}

/* ---------- Auth / account ---------- */

export interface MeResponse {
  userId: string;
  walletAddress: string | null;
  walletSession: boolean;
  profile: { username: string | null; displayName: string | null; avatarUrl: string | null } | null;
  wallets: { address: string; isPrimary: boolean; verifiedAt: string }[];
}

export interface WalletChallenge {
  nonce: string;
  message: string;
  expiresAt: string;
}

export interface WalletVerifyResponse {
  accessToken: string;
  tokenType: string;
  expiresAt: string;
  walletAddress: string;
  userId: string | null;
}

export interface WatchlistItem {
  id: string;
  mint: string;
  note: string | null;
  addedAt: string;
}

export interface Watchlist {
  id: string;
  name: string;
  items: WatchlistItem[];
}

export async function walletChallenge(address: string): Promise<WalletChallenge> {
  const { data } = await http.post<WalletChallenge>("/auth/wallet/challenge", { address });
  return data;
}

export async function walletVerify(
  address: string,
  nonce: string,
  signature: string,
): Promise<WalletVerifyResponse> {
  const { data } = await http.post<WalletVerifyResponse>("/auth/wallet/verify", {
    address,
    nonce,
    signature,
  });
  return data;
}

export async function getMe(): Promise<MeResponse> {
  const { data } = await http.get<MeResponse>("/me");
  return data;
}

export async function linkWallet(
  address: string,
  nonce: string,
  signature: string,
): Promise<{ linked: boolean; address: string }> {
  const { data } = await http.post("/me/wallets", { address, nonce, signature });
  return data;
}

export async function unlinkWallet(
  address: string,
  nonce: string,
  signature: string,
): Promise<{ unlinked: boolean }> {
  const { data } = await http.post("/me/wallets/unlink", { address, nonce, signature });
  return data;
}

export interface ApiStatus {
  providers: { coingecko: boolean; solanaRpc: boolean };
  features: { database: boolean; walletAuth: boolean; supabaseAuth: boolean };
}

export async function getApiStatus(): Promise<ApiStatus> {
  const { data } = await http.get<ApiStatus>("/status");
  return data;
}

export async function getWatchlist(): Promise<Watchlist> {
  const { data } = await http.get<Watchlist>("/watchlist");
  return data;
}

export async function addWatchlistItem(mint: string, note?: string): Promise<WatchlistItem> {
  const { data } = await http.post<WatchlistItem>("/watchlist", { mint, note: note ?? null });
  return data;
}

export async function removeWatchlistItem(id: string): Promise<{ deleted: boolean }> {
  const { data } = await http.delete(`/watchlist/items/${encodeURIComponent(id)}`);
  return data;
}

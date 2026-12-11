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

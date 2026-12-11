"use client";

import { useQuery, useQueryClient, type UseQueryResult } from "@tanstack/react-query";
import {
  getPoolOhlcv,
  getPoolTrades,
  getTokenIdentity,
  getTokenMarket,
  getTokenPools,
  getTokenRisk,
  searchTokens,
} from "./api";
import type {
  TokenIdentityResponse,
  TokenPoolsResponse,
  TokenSearchResponse,
} from "@swapwise/api-contracts";

const STALE_MS = 30_000;

export function useTokenSearch(q: string): UseQueryResult<TokenSearchResponse> {
  return useQuery({
    queryKey: ["token-search", q],
    queryFn: () => searchTokens(q),
    enabled: q.trim().length >= 2,
    staleTime: STALE_MS,
    retry: 1,
  });
}

/** Mint identity — verified on-chain via the Rust API (Task 3.1). */
export function useTokenIdentity(mint: string): UseQueryResult<TokenIdentityResponse> {
  return useQuery({
    queryKey: ["token-identity", mint],
    queryFn: () => getTokenIdentity(mint),
    enabled: mint.length > 0,
    staleTime: STALE_MS,
    retry: 1,
  });
}

/**
 * Pools are fetched ONLY for verified token mints — callers must gate this
 * on `identity.data?.classification` being spl-token-mint/token-2022-mint.
 */
export function useTokenPools(mint: string, enabled = true): UseQueryResult<TokenPoolsResponse> {
  return useQuery({
    queryKey: ["token-pools", mint],
    queryFn: () => getTokenPools(mint),
    enabled: enabled && mint.length > 0,
    staleTime: STALE_MS,
    retry: 1,
  });
}

export function useApiClient() {
  return useQueryClient();
}

export function useTokenMarket(mint: string, pool?: string) {
  return useQuery({
    queryKey: ["token-market", mint, pool ?? ""],
    queryFn: () => getTokenMarket(mint, pool),
    enabled: mint.length > 0,
    staleTime: STALE_MS,
    retry: 1,
  });
}
export function usePoolOhlcv(mint: string, pool: string | null, range: string) {
  return useQuery({
    queryKey: ["pool-ohlcv", mint, pool, range],
    queryFn: () => getPoolOhlcv(mint, pool!, range),
    enabled: !!pool,
    staleTime: STALE_MS,
    retry: 1,
  });
}
export function usePoolTrades(mint: string, pool: string | null) {
  return useQuery({
    queryKey: ["pool-trades", mint, pool],
    queryFn: () => getPoolTrades(mint, pool!),
    enabled: !!pool,
    staleTime: STALE_MS,
    retry: 1,
  });
}
export function useTokenRisk(mint: string, enabled = true) {
  return useQuery({
    queryKey: ["token-risk", mint],
    queryFn: () => getTokenRisk(mint),
    enabled: enabled && mint.length > 0,
    staleTime: STALE_MS,
    retry: 1,
  });
}

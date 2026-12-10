"use client";

import { useQuery, useQueryClient, type UseQueryResult } from "@tanstack/react-query";
import { getTokenIdentity, getTokenPools, searchTokens } from "./api";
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

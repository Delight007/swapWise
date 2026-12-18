"use client";

import { useEffect, useState } from "react";
import Link from "next/link";
import { useRouter } from "next/navigation";
import {
  ShieldCheck,
  Star,
  Droplets,
  Loader2,
  AlertTriangle,
  CheckCircle2,
  Inbox,
  Check,
} from "lucide-react";
import { Workspace, PageHeading, MiniChart } from "@/components/workspace";
import { Card } from "@/components/ui";
import { useTokenIdentity, useTokenPools } from "@/lib/hooks";
import { MarketCard, PriceChart, RecentTrades } from "@/components/token/market-data";
import { ApiRequestError } from "@/lib/api";
import { recordInvestigation } from "@/lib/activity";
import { addWatchlistItem } from "@/lib/api";
import { useAuth } from "@/lib/auth";
import { useQueryClient } from "@tanstack/react-query";
import type { TokenPool } from "@swapwise/api-contracts";

const isVerifiedMint = (c: string | undefined) => c === "spl-token-mint" || c === "token-2022-mint";

function providerUnavailable(e: unknown) {
  return (
    e instanceof ApiRequestError &&
    ["PROVIDER_UNAVAILABLE", "PROVIDER_TIMEOUT", "PROVIDER_RATE_LIMITED"].includes(e.code)
  );
}

function AuthorityRow({ label, value }: { label: string; value: string | null | undefined }) {
  return (
    <div className="flex justify-between gap-3 border-b border-slate-100 py-3 text-xs">
      <span className="text-slate-500">{label}</span>
      <b className="truncate text-right">
        {value ? `${value.slice(0, 6)}…${value.slice(-4)}` : "None / revoked"}
      </b>
    </div>
  );
}

function PoolOption({
  pool,
  selected,
  onSelect,
}: {
  pool: TokenPool;
  selected: boolean;
  onSelect: () => void;
}) {
  return (
    <button
      type="button"
      onClick={onSelect}
      className={`flex w-full items-center gap-3 rounded-xl border p-3 text-left transition ${
        selected
          ? "border-blue-500 bg-blue-50/60"
          : "border-slate-200 bg-white hover:border-blue-300"
      }`}
    >
      <span
        className={`grid h-4 w-4 shrink-0 place-items-center rounded-full border ${
          selected ? "border-blue-600 bg-blue-600" : "border-slate-300"
        }`}
      >
        {selected && <CheckCircle2 size={11} className="text-white" />}
      </span>
      <div className="min-w-0 flex-1">
        <b className="block truncate text-xs">{pool.name ?? pool.poolAddress ?? "Pool"}</b>
        <span className="text-[10px] text-slate-400">
          {pool.dexId ?? "Unknown DEX"} · {pool.poolAddress?.slice(0, 6)}…
          {pool.poolAddress?.slice(-4)}
        </span>
      </div>
      <span className="text-[10px] font-semibold text-slate-500">
        {pool.liquidityUsd != null
          ? `$${pool.liquidityUsd >= 1_000_000 ? `${(pool.liquidityUsd / 1_000_000).toFixed(1)}M` : pool.liquidityUsd >= 1_000 ? `${(pool.liquidityUsd / 1_000).toFixed(1)}K` : pool.liquidityUsd.toFixed(0)}`
          : "Liquidity n/a"}
      </span>
    </button>
  );
}

export function TokenInvestigation({ mint }: { mint: string }) {
  const router = useRouter();
  useEffect(() => {
    recordInvestigation(mint);
  }, [mint]);
  const identity = useTokenIdentity(mint);
  const verified = isVerifiedMint(identity.data?.classification);
  // Sequential flow: pools only after identity confirms a supported mint.
  const pools = useTokenPools(mint, verified);

  // `null` = no explicit user choice → fall back to the liquidity-based
  // default (never a safety recommendation).
  const [userSelectedPool, setUserSelectedPool] = useState<string | null>(null);

  const id = identity.data;
  const poolList = pools.data?.pools ?? [];
  const selectedPool = userSelectedPool ?? pools.data?.defaultPoolAddress ?? null;
  const needsExplicitSelection = poolList.length > 0 && pools.data?.defaultPoolAddress == null;
  const { user } = useAuth();
  const queryClient = useQueryClient();
  const [watchlistState, setWatchlistState] = useState<"idle" | "busy" | "added" | "error">("idle");

  async function onAddToWatchlist() {
    if (!user) {
      router.push("/login");
      return;
    }
    setWatchlistState("busy");
    try {
      await addWatchlistItem(mint);
      setWatchlistState("added");
      void queryClient.invalidateQueries({ queryKey: ["watchlist"] });
    } catch {
      setWatchlistState("error");
    }
  }

  return (
    <Workspace>
      <Link
        href="/investigate"
        className="mb-5 inline-flex items-center gap-2 text-xs font-semibold text-slate-500"
      >
        ← Back to Search
      </Link>
      <PageHeading
        title="Token Investigation"
        description={`Mint address: ${mint}`}
        action={
          <button
            className="btn btn-primary"
            disabled={watchlistState === "busy" || watchlistState === "added"}
            onClick={onAddToWatchlist}
          >
            {watchlistState === "added" ? (
              <Check size={14} />
            ) : watchlistState === "busy" ? (
              <Loader2 size={14} className="animate-spin" />
            ) : (
              <Star size={14} />
            )}
            {watchlistState === "added"
              ? "Added to Watchlist"
              : watchlistState === "error"
                ? "Try again"
                : !user
                  ? "Sign in to save"
                  : "Add to Watchlist"}
          </button>
        }
      />

      {/* Identity status */}
      {identity.isPending && (
        <p className="flex items-center gap-2 py-6 text-xs text-slate-400">
          <Loader2 size={14} className="animate-spin" /> Verifying mint on-chain…
        </p>
      )}
      {identity.isError && (
        <p
          className={`flex items-center gap-2 rounded-lg p-3 text-xs ${
            providerUnavailable(identity.error)
              ? "bg-amber-50 text-amber-700"
              : "bg-red-50 text-red-700"
          }`}
        >
          <AlertTriangle size={14} />
          {providerUnavailable(identity.error)
            ? "On-chain verification is temporarily unavailable. No identity data is fabricated."
            : "Could not verify this mint address."}
        </p>
      )}
      {id && !verified && (
        <p className="flex items-center gap-2 rounded-lg bg-slate-100 p-3 text-xs text-slate-600">
          <AlertTriangle size={14} />
          {id.classification === "missing"
            ? "No account exists at this address on-chain."
            : "This address is not a supported SPL Token / Token-2022 mint."}
        </p>
      )}

      {verified && id && (
        <>
          <div className="mb-4 flex flex-wrap items-center gap-2">
            <span className="rounded-full bg-emerald-50 px-3 py-1 text-[10px] font-semibold text-emerald-700">
              {id.tokenProgram === "token-2022" ? "Token-2022 mint" : "SPL Token mint"}
            </span>
            <span className="rounded-full bg-blue-50 px-3 py-1 text-[10px] font-semibold text-blue-700">
              Verified on-chain
            </span>
            <span className="text-[10px] text-slate-400">
              via {id.source} · {id.observedAt}
            </span>
          </div>

          <div className="grid gap-4 lg:grid-cols-[1.4fr_1fr]">
            <Card className="p-5">
              <div className="flex items-center gap-3">
                <div className="grid h-11 w-11 place-items-center rounded-full bg-emerald-50 text-emerald-600">
                  <ShieldCheck size={23} />
                </div>
                <div>
                  <h2 className="text-base font-semibold">
                    {id.decimals != null ? `Decimals: ${id.decimals}` : "Token details"}
                  </h2>
                  <p className="text-[11px] text-slate-400">
                    Supply: {id.supply ?? "unavailable"} (raw base units)
                  </p>
                </div>
              </div>
              <div className="mt-5">
                <MiniChart />
              </div>
              <p className="mt-2 text-[10px] text-slate-400">
                Price history requires pool-level market data — not yet connected.
              </p>
            </Card>
            <Card className="p-5">
              <h3 className="text-sm font-semibold">On-chain Identity</h3>
              <AuthorityRow label="Mint Authority" value={id.mintAuthority} />
              <AuthorityRow label="Freeze Authority" value={id.freezeAuthority} />
              <AuthorityRow label="Owner Program" value={id.ownerProgram} />
              <div className="flex justify-between py-3 text-xs">
                <span className="text-slate-500">Initialized</span>
                <b>{id.isInitialized == null ? "Unknown" : id.isInitialized ? "Yes" : "No"}</b>
              </div>
            </Card>
          </div>

          {/* Pool selection */}
          <Card className="mt-4 p-5">
            <div className="flex items-center justify-between">
              <h3 className="text-sm font-semibold">Liquidity Pools</h3>
              <span className="text-[10px] text-slate-400">
                via {pools.data?.source ?? "coingecko"} · page 1, not exhaustive
              </span>
            </div>
            {pools.isPending && verified && (
              <p className="flex items-center gap-2 py-4 text-xs text-slate-400">
                <Loader2 size={14} className="animate-spin" /> Loading pools…
              </p>
            )}
            {pools.isError && (
              <p
                className={`mt-3 flex items-center gap-2 rounded-lg p-3 text-xs ${
                  providerUnavailable(pools.error)
                    ? "bg-amber-50 text-amber-700"
                    : "bg-red-50 text-red-700"
                }`}
              >
                <AlertTriangle size={14} />
                {providerUnavailable(pools.error)
                  ? "Pool data is temporarily unavailable."
                  : "Could not load pools."}
              </p>
            )}
            {pools.data && poolList.length === 0 && (
              <p className="flex items-center gap-2 py-4 text-xs text-slate-400">
                <Inbox size={14} /> No liquidity pools reported for this token.
              </p>
            )}
            {poolList.length > 0 && (
              <>
                {pools.data?.defaultPoolAddress && (
                  <p className="mt-3 rounded-lg bg-blue-50/70 px-3 py-2 text-[10px] text-blue-800">
                    <Droplets size={11} className="mr-1 inline" />
                    Preselected: highest reported liquidity — a liquidity-based default, not a
                    safety recommendation.
                  </p>
                )}
                {needsExplicitSelection && (
                  <p className="mt-3 rounded-lg bg-amber-50 px-3 py-2 text-[10px] text-amber-700">
                    No pool reports liquidity — select a pool explicitly to continue.
                  </p>
                )}
                <div className="mt-3 space-y-2">
                  {poolList.map((p, i) => (
                    <PoolOption
                      key={p.poolAddress ?? `${p.name ?? "pool"}-${i}`}
                      pool={p}
                      selected={selectedPool === p.poolAddress}
                      onSelect={() => setUserSelectedPool(p.poolAddress)}
                    />
                  ))}
                </div>
              </>
            )}
          </Card>
        </>
      )}

      {/* M4: market data, chart, trades — driven by selected pool */}
      <div className="mt-4 grid gap-4 lg:grid-cols-2">
        <MarketCard mint={mint} pool={selectedPool} />
        <Card className="p-5">
          <h3 className="mb-2 text-sm font-semibold">Recent Trades</h3>
          <RecentTrades mint={mint} pool={selectedPool} />
        </Card>
      </div>
      <Card className="mt-4 p-5">
        <h3 className="mb-2 text-sm font-semibold">Price Chart</h3>
        <PriceChart mint={mint} pool={selectedPool} />
      </Card>

      <p className="mt-4 text-[10px] text-slate-400">
        Identity verified via Solana RPC; pools via CoinGecko. Liquidity figures are
        provider-reported, not independently verified. No safety conclusions are made.
      </p>
    </Workspace>
  );
}

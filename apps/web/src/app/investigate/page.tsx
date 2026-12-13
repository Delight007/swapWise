"use client";
import { Suspense } from "react";
import { useSearchParams } from "next/navigation";
import { Flame, Coins, Globe2, type LucideIcon } from "lucide-react";
import { Workspace, PageHeading } from "@/components/workspace";
import { Card } from "@/components/ui";
import { TokenSearch } from "@/components/token-search";
import { parseInvestigationParams } from "@/lib/investigation-params";
import Link from "next/link";
const categories = ["DeFi", "Meme", "AI", "Gaming", "Social"];

function SearchSection() {
  const params = useSearchParams();
  return <TokenSearch initialQuery={params.get("q") ?? ""} />;
}

/** Restores the mint+pool handoff from /token/[mint] (URL-driven, refresh-safe). */
function InvestigationContext() {
  const params = useSearchParams();
  const { mint, pool } = parseInvestigationParams((k) => params.get(k));
  if (!mint) return null;
  return (
    <Card className="mb-4 border-blue-200 bg-blue-50/50 p-4">
      <p className="text-[10px] font-semibold uppercase tracking-wide text-blue-700">
        Investigation context
      </p>
      <p className="mt-1 text-xs text-slate-600">
        Token{" "}
        <span className="font-mono">
          {mint.slice(0, 8)}…{mint.slice(-6)}
        </span>
        {pool && (
          <>
            {" "}
            · Pool{" "}
            <span className="font-mono">
              {pool.slice(0, 8)}…{pool.slice(-6)}
            </span>
          </>
        )}
      </p>
      <p className="mt-1 text-[10px] text-slate-400">
        Selection carried over from the token page. The full investigation report is not yet
        available — no data is fabricated.
      </p>
      <Link
        href={`/token/${mint}`}
        className="mt-2 inline-block text-[10px] font-semibold text-blue-600 hover:underline"
      >
        ← Back to token
      </Link>
    </Card>
  );
}

export default function Investigate() {
  return (
    <Workspace>
      <PageHeading
        title="Explore Solana Tokens"
        description="Find and research any token on Solana."
      />
      <Suspense fallback={null}>
        <InvestigationContext />
      </Suspense>
      <div className="relative overflow-hidden rounded-2xl border border-blue-100 bg-gradient-to-r from-white via-blue-50 to-blue-100/70 p-6 md:p-8">
        <div className="relative z-10 max-w-2xl">
          <span className="eyebrow">Token Discovery</span>
          <h2 className="mt-3 text-2xl font-bold">What token are you researching?</h2>
          <p className="mt-2 text-xs text-slate-500">
            Search by token name, symbol or Solana mint address.
          </p>
          <div className="mt-5">
            <Suspense fallback={null}>
              <SearchSection />
            </Suspense>
          </div>
        </div>
        <div className="absolute -right-5 -top-12 hidden h-64 w-64 rounded-full border-[30px] border-blue-200/50 md:block" />
        <div className="absolute right-16 top-16 hidden h-24 w-24 rounded-3xl bg-gradient-to-br from-cyan-300 to-indigo-500 opacity-70 shadow-xl rotate-12 md:block" />
      </div>
      <div className="mt-7">
        <h3 className="text-sm font-semibold">Popular Categories</h3>
        <div className="mt-3 flex flex-wrap gap-2">
          {categories.map((c) => (
            <button
              key={c}
              className="rounded-full border border-slate-200 bg-white px-5 py-2 text-xs font-semibold text-slate-600 hover:border-blue-300 hover:text-blue-600"
            >
              {c}
            </button>
          ))}
        </div>
      </div>
      <div className="mt-8">
        <div className="flex items-center justify-between">
          <h3 className="text-sm font-semibold">Trending Tokens</h3>
          <span className="text-[10px] text-slate-400">Provider data not connected</span>
        </div>
        <div className="mt-3 grid gap-3 md:grid-cols-3">
          {(
            [
              ["SOL", "Solana", Coins],
              ["JTO", "Jito", Globe2],
              ["BONK", "Bonk", Flame],
            ] as const
          ).map(([symbol, name, Icon]: readonly [string, string, LucideIcon]) => (
            <Card key={symbol} className="flex items-center gap-3 p-4">
              <div className="grid h-10 w-10 place-items-center rounded-full bg-blue-50 text-blue-600">
                <Icon size={20} />
              </div>
              <div>
                <b className="block text-xs">{name}</b>
                <span className="text-[10px] text-slate-400">{symbol}</span>
              </div>
              <span className="ml-auto text-[10px] text-slate-400">Unavailable</span>
            </Card>
          ))}
        </div>
      </div>
      <p className="mt-5 text-[10px] text-slate-400">
        Search results are candidates — identity is verified on-chain before any investigation.
        Trending tokens require live provider data.
      </p>
    </Workspace>
  );
}

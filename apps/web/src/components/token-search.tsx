"use client";

import Link from "next/link";
import { Search, Loader2, AlertTriangle, Inbox } from "lucide-react";
import { useEffect, useState } from "react";
import { useTokenSearch } from "@/lib/hooks";
import { ApiRequestError } from "@/lib/api";
import type { TokenSearchCandidate } from "@swapwise/api-contracts";

function CandidateCard({ c }: { c: TokenSearchCandidate }) {
  return (
    <Link
      href={`/token/${c.mint}`}
      className="flex items-center gap-3 rounded-xl border border-slate-200 bg-white p-3 transition hover:border-blue-300"
    >
      <div className="grid h-9 w-9 shrink-0 place-items-center rounded-full bg-blue-50 text-blue-600">
        {c.iconUrl ? (
          // eslint-disable-next-line @next/next/no-img-element
          <img src={c.iconUrl} alt="" className="h-6 w-6 rounded-full" />
        ) : (
          <Search size={15} />
        )}
      </div>
      <div className="min-w-0 flex-1">
        <b className="block truncate text-xs">{c.name ?? c.symbol ?? "Unnamed token"}</b>
        <span className="text-[10px] text-slate-400">
          {c.symbol ? `$${c.symbol} · ` : ""}
          {c.mint.slice(0, 6)}…{c.mint.slice(-4)} · {c.pools.length} pool
          {c.pools.length === 1 ? "" : "s"}
        </span>
      </div>
      <span className="rounded-full bg-amber-50 px-2 py-0.5 text-[9px] font-semibold text-amber-700">
        Candidate — verify
      </span>
    </Link>
  );
}

/** Debounced token search wired to GET /api/v1/tokens/search. */
export function TokenSearch({ initialQuery = "" }: { initialQuery?: string }) {
  const [q, setQ] = useState(initialQuery);
  const [debounced, setDebounced] = useState(initialQuery.trim());

  useEffect(() => {
    const t = setTimeout(() => setDebounced(q.trim()), 350);
    return () => clearTimeout(t);
  }, [q]);

  const { data, isPending, isError, error } = useTokenSearch(debounced);
  const providerDown =
    isError &&
    error instanceof ApiRequestError &&
    ["PROVIDER_UNAVAILABLE", "PROVIDER_TIMEOUT", "PROVIDER_RATE_LIMITED"].includes(error.code);

  return (
    <div>
      <div className="relative">
        <Search className="absolute left-3 top-1/2 -translate-y-1/2 text-slate-400" size={16} />
        <input
          value={q}
          onChange={(e) => setQ(e.target.value)}
          placeholder="Search by token name, symbol or mint address..."
          className="w-full rounded-xl border border-slate-200 bg-white py-2.5 pl-9 pr-3 text-xs outline-none focus:border-blue-400"
        />
      </div>

      <div className="mt-3 space-y-2">
        {debounced.length >= 2 && isPending && (
          <p className="flex items-center gap-2 py-4 text-xs text-slate-400">
            <Loader2 size={14} className="animate-spin" /> Searching…
          </p>
        )}
        {debounced.length >= 2 && isError && !providerDown && (
          <p className="flex items-center gap-2 rounded-lg bg-red-50 p-3 text-xs text-red-700">
            <AlertTriangle size={14} /> Search failed — please try again.
          </p>
        )}
        {providerDown && (
          <p className="flex items-center gap-2 rounded-lg bg-amber-50 p-3 text-xs text-amber-700">
            <AlertTriangle size={14} /> Token search is temporarily unavailable (provider not
            configured or unreachable). No results are fabricated.
          </p>
        )}
        {data && data.results.length === 0 && (
          <p className="flex items-center gap-2 py-4 text-xs text-slate-400">
            <Inbox size={14} /> No tokens found for “{data.query}”.
          </p>
        )}
        {data?.results.map((c) => (
          <CandidateCard key={c.mint} c={c} />
        ))}
        {data && data.results.length > 0 && (
          <p className="pt-1 text-[10px] text-slate-400">
            {data.resultCount} candidate{data.resultCount === 1 ? "" : "s"} — page 1 only, not
            exhaustive. Candidates are not verified; identity is checked on the token page.
          </p>
        )}
      </div>
    </div>
  );
}

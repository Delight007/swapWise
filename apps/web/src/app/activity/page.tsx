"use client";
import { useEffect, useState } from "react";
import Link from "next/link";
import { Search, Star, Trash2, ArrowRight } from "lucide-react";
import { Workspace, PageHeading, Placeholder } from "@/components/workspace";
import { Card } from "@/components/ui";
import { getActivity, clearActivity, type ActivityEntry } from "@/lib/activity";
import { useTokenMarket } from "@/lib/hooks";

function timeAgo(iso: string): string {
  const diff = Date.now() - new Date(iso).getTime();
  const m = Math.floor(diff / 60000);
  if (m < 1) return "just now";
  if (m < 60) return `${m}m ago`;
  const h = Math.floor(m / 60);
  if (h < 24) return `${h}h ago`;
  return `${Math.floor(h / 24)}d ago`;
}

function ActivityRow({ entry }: { entry: ActivityEntry }) {
  const market = useTokenMarket(entry.mint);
  const price = market.data?.priceUsd ?? null;
  const change = market.data?.priceChange24hPct ?? null;
  return (
    <Link
      href={`/token/${entry.mint}`}
      className="flex items-center gap-3 border-b border-slate-50 px-5 py-3.5 text-xs last:border-0 hover:bg-slate-50"
    >
      <span className="grid h-8 w-8 place-items-center rounded-lg bg-blue-50 text-blue-600">
        <Search size={14} />
      </span>
      <div className="min-w-0 flex-1">
        <b className="block truncate font-mono text-[11px]">
          {entry.mint.slice(0, 10)}…{entry.mint.slice(-6)}
        </b>
        <span className="text-[10px] text-slate-400">Token investigation</span>
      </div>
      <div className="text-right">
        <b className="block text-xs">
          {price != null ? `$${price < 0.01 ? price.toExponential(2) : price.toFixed(4)}` : "—"}
        </b>
        <span
          className={`text-[10px] ${change != null && change >= 0 ? "text-emerald-600" : change != null ? "text-red-500" : "text-slate-400"}`}
        >
          {change != null ? `${change >= 0 ? "+" : ""}${change.toFixed(2)}%` : "24h"}
        </span>
      </div>
      <span className="w-16 text-right text-[10px] text-slate-400">{timeAgo(entry.visitedAt)}</span>
      <ArrowRight size={13} className="text-slate-300" />
    </Link>
  );
}

export default function ActivityPage() {
  const [entries, setEntries] = useState<ActivityEntry[] | null>(null);

  useEffect(() => {
    // Defer past the effect body — avoids synchronous setState cascade.
    const id = setTimeout(() => setEntries(getActivity()), 0);
    return () => clearTimeout(id);
  }, []);

  return (
    <Workspace>
      <PageHeading
        title="Activity History"
        description="Tokens you have investigated on this device."
        action={
          entries && entries.length > 0 ? (
            <button
              onClick={() => {
                clearActivity();
                setEntries([]);
              }}
              className="btn btn-outline !py-2 text-xs"
            >
              <Trash2 size={13} /> Clear history
            </button>
          ) : undefined
        }
      />
      <div className="mb-5 flex flex-wrap gap-2">
        {["Investigations", "Watchlist", "Settings"].map((x, i) => (
          <button
            key={x}
            className={`rounded-lg px-4 py-2 text-xs font-semibold ${i === 0 ? "bg-blue-600 text-white" : "border border-slate-200 bg-white text-slate-500"}`}
          >
            {x}
          </button>
        ))}
      </div>
      {entries === null ? (
        <Placeholder title="Loading…" description="Reading your local history." />
      ) : entries.length === 0 ? (
        <Placeholder
          title="No activity yet"
          description="Investigate a token from the Investigate page — your visits will appear here with live prices."
        />
      ) : (
        <Card className="overflow-hidden">
          <div className="flex items-center gap-2 border-b border-slate-100 bg-slate-50 px-5 py-3 text-[10px] font-semibold uppercase tracking-wide text-slate-500">
            <Star size={12} className="text-blue-500" />
            Recent investigations · stored locally on this device
          </div>
          {entries.map((e) => (
            <ActivityRow key={e.mint} entry={e} />
          ))}
        </Card>
      )}
      <p className="mt-3 text-[10px] text-slate-400">
        Activity history is stored in this browser only — it is not synced to your account.
      </p>
    </Workspace>
  );
}

"use client";

import { Loader2, AlertTriangle } from "lucide-react";
import { useTokenRisk } from "@/lib/hooks";
import { ApiRequestError } from "@/lib/api";

const statusLabel = (s: string) =>
  s === "active" ? "Active" : s === "revoked" ? "Revoked / none" : "Unknown";
const statusColor = (s: string) =>
  s === "active" ? "text-amber-600" : s === "revoked" ? "text-emerald-600" : "text-slate-400";

/** Evidence-based risk panel — NO composite score, NO safety verdict. */
export function RiskPanel({ mint }: { mint: string }) {
  const { data, isPending, isError, error } = useTokenRisk(mint);
  if (isPending)
    return (
      <p className="flex items-center gap-2 py-4 text-xs text-slate-400">
        <Loader2 size={13} className="animate-spin" /> Loading risk evidence…
      </p>
    );
  if (isError || !data)
    return (
      <p className="flex items-center gap-2 rounded-lg bg-amber-50 p-3 text-xs text-amber-700">
        <AlertTriangle size={13} />{" "}
        {error instanceof ApiRequestError && error.code.startsWith("PROVIDER")
          ? "Risk data temporarily unavailable."
          : "Could not load risk evidence."}
      </p>
    );

  const hc = data.holderConcentration;
  const rows: [string, string][] = [
    ["Mint Authority", statusLabel(data.mintAuthorityStatus)],
    ["Freeze Authority", statusLabel(data.freezeAuthorityStatus)],
    ["Initialized", data.isInitialized == null ? "Unknown" : data.isInitialized ? "Yes" : "No"],
    ["Pools found (page 1)", String(data.poolCount)],
    [
      "Liquidity (returned pools)",
      data.reportedLiquidityAcrossReturnedPoolsUsd != null
        ? `$${data.reportedLiquidityAcrossReturnedPoolsUsd.toLocaleString()}`
        : "—",
    ],
    [
      "Top-10 holder concentration",
      hc.status === "calculated" && hc.top10Pct != null
        ? `${hc.top10Pct.toFixed(1)}% (${hc.holderCount ?? "?"} holders${hc.truncated ? ", partial" : ""})`
        : "Unavailable",
    ],
  ];
  return (
    <div>
      {rows.map(([k, v]) => (
        <div key={k} className="flex justify-between border-b border-slate-100 py-2.5 text-xs">
          <span className="text-slate-500">{k}</span>
          <b
            className={
              k.includes("Authority")
                ? statusColor(
                    v === "Active" ? "active" : v === "Revoked / none" ? "revoked" : "unknown",
                  )
                : ""
            }
          >
            {v}
          </b>
        </div>
      ))}
      <p className="mt-2 text-[9px] text-slate-400">
        Evidence only — no composite score or safety verdict. Sources: {data.sources.join(", ")} ·{" "}
        {data.observedAt}
        {hc.status === "calculated" ? ` · ${hc.method}` : ""}
      </p>
    </div>
  );
}

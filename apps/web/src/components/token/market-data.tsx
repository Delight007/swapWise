"use client";

import { useEffect, useRef, useState } from "react";
import {
  CandlestickSeries,
  createChart,
  ColorType,
  type IChartApi,
  type ISeriesApi,
} from "lightweight-charts";
import { Loader2, AlertTriangle, Inbox } from "lucide-react";
import { Card } from "@/components/ui";
import { usePoolOhlcv, usePoolTrades, useTokenMarket } from "@/lib/hooks";
import { ApiRequestError } from "@/lib/api";

const providerDown = (e: unknown) =>
  e instanceof ApiRequestError &&
  ["PROVIDER_UNAVAILABLE", "PROVIDER_TIMEOUT", "PROVIDER_RATE_LIMITED"].includes(e.code);

const fmtUsd = (n: number | null | undefined) =>
  n == null
    ? "—"
    : `$${n >= 1e9 ? `${(n / 1e9).toFixed(2)}B` : n >= 1e6 ? `${(n / 1e6).toFixed(2)}M` : n >= 1e3 ? `${(n / 1e3).toFixed(1)}K` : n.toFixed(2)}`;

export function MarketMetrics({ mint, pool }: { mint: string; pool: string | null }) {
  const { data, isPending, isError, error } = useTokenMarket(mint, pool ?? undefined);
  if (isPending)
    return (
      <p className="flex items-center gap-2 py-3 text-xs text-slate-400">
        <Loader2 size={13} className="animate-spin" /> Loading market data…
      </p>
    );
  if (isError || !data)
    return (
      <p className="rounded-lg bg-amber-50 p-3 text-xs text-amber-700">
        Market data {providerDown(error) ? "temporarily unavailable" : "could not be loaded"}.
      </p>
    );
  const rows: [string, string][] = [
    ["Price (USD)", data.priceUsd != null ? `$${data.priceUsd}` : "—"],
    ["Market Cap", fmtUsd(data.marketCapUsd)],
    ["FDV", fmtUsd(data.fdvUsd)],
    ["Volume 24h", fmtUsd(data.volume24hUsd)],
    ["24h Change", data.priceChange24hPct != null ? `${data.priceChange24hPct.toFixed(2)}%` : "—"],
    [
      "Liquidity (one pool)",
      data.liquidityUsd != null
        ? `${fmtUsd(data.liquidityUsd)}${data.liquidityPoolAddress ? ` · ${data.liquidityPoolAddress.slice(0, 4)}…` : ""}`
        : "—",
    ],
  ];
  return (
    <div>
      {rows.map(([k, v]) => (
        <div key={k} className="flex justify-between border-b border-slate-100 py-2.5 text-xs">
          <span className="text-slate-500">{k}</span>
          <b>{v}</b>
        </div>
      ))}
      <p className="mt-2 text-[9px] text-slate-400">
        via {data.source} · {data.observedAt} · estimates, not verified
      </p>
    </div>
  );
}

export function PriceChart({ mint, pool }: { mint: string; pool: string | null }) {
  const [range, setRange] = useState("1w");
  const { data, isPending, isError } = usePoolOhlcv(mint, pool, range);
  const ref = useRef<HTMLDivElement>(null);
  const chartRef = useRef<{ chart: IChartApi; series: ISeriesApi<"Candlestick"> } | null>(null);

  useEffect(() => {
    if (!ref.current) return;
    const chart = createChart(ref.current, {
      layout: { background: { type: ColorType.Solid, color: "transparent" }, textColor: "#64748b" },
      grid: { vertLines: { color: "#f1f5f9" }, horzLines: { color: "#f1f5f9" } },
      timeScale: { borderColor: "#e2e8f0" },
      rightPriceScale: { borderColor: "#e2e8f0" },
      height: 260,
    });
    const series = chart.addSeries(CandlestickSeries, {
      upColor: "#16A37A",
      downColor: "#DC5965",
      borderVisible: false,
      wickUpColor: "#16A37A",
      wickDownColor: "#DC5965",
    });
    chartRef.current = { chart, series };
    const ro = new ResizeObserver(() => chart.applyOptions({ width: ref.current!.clientWidth }));
    ro.observe(ref.current);
    return () => {
      ro.disconnect();
      chart.remove();
      chartRef.current = null;
    };
  }, []);

  useEffect(() => {
    const s = chartRef.current?.series;
    if (!s || !data) return;
    s.setData(
      data.candles.map((c) => ({ time: c.t as never, open: c.o, high: c.h, low: c.l, close: c.c })),
    );
    chartRef.current?.chart.timeScale().fitContent();
  }, [data]);

  return (
    <div>
      <div className="mb-2 flex gap-1">
        {(["1d", "1w", "1m"] as const).map((r) => (
          <button
            key={r}
            onClick={() => setRange(r)}
            className={`rounded-lg px-3 py-1.5 text-[10px] font-semibold ${range === r ? "bg-blue-600 text-white" : "bg-slate-100 text-slate-500"}`}
          >
            {r.toUpperCase()}
          </button>
        ))}
      </div>
      {!pool ? (
        <p className="flex items-center gap-2 py-8 text-xs text-slate-400">
          <Inbox size={14} /> Select a liquidity pool to view its price chart.
        </p>
      ) : isPending ? (
        <p className="flex items-center gap-2 py-8 text-xs text-slate-400">
          <Loader2 size={14} className="animate-spin" /> Loading candles…
        </p>
      ) : isError ? (
        <p className="flex items-center gap-2 rounded-lg bg-amber-50 p-3 text-xs text-amber-700">
          <AlertTriangle size={14} /> Chart data unavailable for this pool/range.
        </p>
      ) : data && data.candles.length === 0 ? (
        <p className="py-8 text-center text-xs text-slate-400">
          No candle data reported for this pool and range.
        </p>
      ) : (
        <div ref={ref} className="w-full" />
      )}
      {data && data.candles.length > 0 && (
        <p className="mt-1 text-[9px] text-slate-400">
          {data.granularity} candles · quoted in {data.quoteSymbol ?? "pool quote asset"} ·{" "}
          {data.source} · {data.observedAt}
        </p>
      )}
    </div>
  );
}

export function RecentTrades({ mint, pool }: { mint: string; pool: string | null }) {
  const { data, isPending, isError } = usePoolTrades(mint, pool);
  if (!pool)
    return <p className="py-4 text-xs text-slate-400">Select a pool to view recent trades.</p>;
  if (isPending)
    return (
      <p className="flex items-center gap-2 py-4 text-xs text-slate-400">
        <Loader2 size={13} className="animate-spin" /> Loading trades…
      </p>
    );
  if (isError || !data)
    return (
      <p className="rounded-lg bg-amber-50 p-3 text-xs text-amber-700">Trade data unavailable.</p>
    );
  if (data.trades.length === 0)
    return <p className="py-4 text-xs text-slate-400">No recent trades reported.</p>;
  return (
    <div className="space-y-1.5">
      {data.trades.slice(0, 10).map((t, i) => (
        <div key={t.txHash ?? i} className="flex items-center gap-2 text-xs">
          <span
            className={`rounded px-1.5 py-0.5 text-[9px] font-semibold ${t.side === "buy" ? "bg-emerald-50 text-emerald-700" : t.side === "sell" ? "bg-red-50 text-red-600" : "bg-slate-100 text-slate-500"}`}
          >
            {t.side ?? "?"}
          </span>
          <span className="font-semibold text-slate-600">
            {t.priceUsd != null ? `$${t.priceUsd}` : "—"}
          </span>
          <span className="font-semibold text-slate-400">
            {t.amountUsd != null ? fmtUsd(t.amountUsd) : ""}
          </span>
          {t.txHash && (
            <a
              href={`https://solscan.io/tx/${t.txHash}`}
              target="_blank"
              rel="noreferrer"
              className="ml-auto text-[9px] text-blue-500 hover:underline"
            >
              tx ↗
            </a>
          )}
        </div>
      ))}
      <p className="pt-1 text-[9px] text-slate-400">
        via {data.source} · {data.observedAt}
      </p>
    </div>
  );
}

export function MarketCard({ mint, pool }: { mint: string; pool: string | null }) {
  return (
    <Card className="p-5">
      <h3 className="mb-2 text-sm font-semibold">Market Data</h3>
      <MarketMetrics mint={mint} pool={pool} />
    </Card>
  );
}

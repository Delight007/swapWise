"use client";
import Link from "next/link";
import { useQuery } from "@tanstack/react-query";
import {
  ArrowRight,
  Search,
  Star,
  ShieldCheck,
  Database,
  Wallet,
  type LucideIcon,
} from "lucide-react";
import { Workspace, PageHeading, Placeholder } from "@/components/workspace";
import { Card } from "@/components/ui";
import { useAuth } from "@/lib/auth";
import { getApiStatus, getWatchlist } from "@/lib/api";

export default function Overview() {
  const { accessToken } = useAuth();

  const status = useQuery({ queryKey: ["api-status"], queryFn: getApiStatus });
  const watchlist = useQuery({
    queryKey: ["watchlist"],
    queryFn: getWatchlist,
    enabled: Boolean(accessToken),
  });

  const providersOnline = status.data
    ? Number(status.data.providers.coingecko) + Number(status.data.providers.solanaRpc)
    : null;
  const tracked = accessToken ? watchlist.data?.items.length : null;

  const stats: readonly [string, string, string, LucideIcon][] = [
    [
      "Tokens Tracked",
      tracked != null ? String(tracked) : "—",
      tracked != null
        ? "in your watchlist"
        : watchlist.isError
          ? "unavailable"
          : accessToken
            ? "loading…"
            : "sign in to track",
      Star,
    ],
    [
      "Data Providers",
      providersOnline != null ? `${providersOnline}/2 online` : "—",
      "CoinGecko + Solana RPC",
      Database,
    ],
    [
      "Wallet Auth",
      status.data ? (status.data.features.walletAuth ? "Enabled" : "Disabled") : "—",
      "Phantom signature login",
      Wallet,
    ],
    [
      "Account",
      accessToken ? "Signed in" : "Guest",
      accessToken ? "session active" : "sign in for persistence",
      ShieldCheck,
    ],
  ];

  return (
    <Workspace>
      <PageHeading
        title="Market Overview"
        description="Stay informed with Solana market research insights."
      />
      <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
        {stats.map(([label, value, sub, Icon]) => (
          <Card key={label} className="p-4">
            <div className="flex items-center justify-between text-xs text-slate-500">
              <span>{label}</span>
              <Icon size={15} />
            </div>
            <b className="mt-3 block font-semibold text-2xl">{value}</b>
            <small className="text-[10px] text-slate-400">{sub}</small>
          </Card>
        ))}
      </div>
      <div className="mt-4 grid gap-4 xl:grid-cols-[1fr_270px]">
        <Card className="p-5">
          <div className="mb-4 flex items-center justify-between">
            <div>
              <h2 className="text-sm font-semibold">Provider Status</h2>
              <p className="mt-1 text-[11px] text-slate-400">
                Live configuration reported by the SwapWise API.
              </p>
            </div>
            {status.isLoading ? (
              <span className="rounded-full bg-slate-100 px-2 py-1 text-[10px] text-slate-500">
                Checking…
              </span>
            ) : status.isError ? (
              <span className="rounded-full bg-red-50 px-2 py-1 text-[10px] text-red-600">
                API unreachable
              </span>
            ) : (
              <span className="rounded-full bg-emerald-50 px-2 py-1 text-[10px] text-emerald-700">
                API online
              </span>
            )}
          </div>
          {status.data ? (
            <div className="grid gap-2 sm:grid-cols-2">
              {(
                [
                  ["CoinGecko market data", status.data.providers.coingecko],
                  ["Solana RPC (on-chain)", status.data.providers.solanaRpc],
                  ["Postgres persistence", status.data.features.database],
                  ["Supabase auth", status.data.features.supabaseAuth],
                ] as const
              ).map(([label, ok]) => (
                <div
                  key={label}
                  className="flex items-center gap-2 rounded-xl border border-slate-100 px-3 py-2.5 text-xs"
                >
                  <span
                    className={`h-2 w-2 rounded-full ${ok ? "bg-emerald-500" : "bg-slate-300"}`}
                  />
                  <span className="flex-1">{label}</span>
                  <span className="text-[10px] text-slate-400">{ok ? "online" : "offline"}</span>
                </div>
              ))}
            </div>
          ) : (
            <div className="grid h-40 place-items-center rounded-xl border border-dashed border-slate-200 text-xs text-slate-400">
              {status.isLoading ? "Checking providers…" : "Status unavailable"}
            </div>
          )}
        </Card>
        <Card className="p-5">
          <h2 className="text-sm font-semibold">Quick Actions</h2>
          <div className="mt-3 space-y-2">
            <Link href="/investigate" className="sidebar-link">
              <Search size={15} />
              Search Token <ArrowRight className="ml-auto" size={13} />
            </Link>
            <Link href="/watchlist" className="sidebar-link">
              <Star size={15} />
              View Watchlist <ArrowRight className="ml-auto" size={13} />
            </Link>
            <Link href="/investigate" className="sidebar-link">
              <ShieldCheck size={15} />
              Check Security <ArrowRight className="ml-auto" size={13} />
            </Link>
          </div>
        </Card>
      </div>
      <Card className="mt-4 p-5">
        <div className="flex items-center justify-between">
          <div>
            <h2 className="text-sm font-semibold">Watchlist</h2>
            <p className="mt-1 text-[11px] text-slate-400">
              {accessToken
                ? "Tokens you track — open one to investigate."
                : "Sign in to persist a watchlist across devices."}
            </p>
          </div>
          <Link href="/watchlist" className="text-xs font-semibold text-blue-600 hover:underline">
            Open watchlist →
          </Link>
        </div>
        {accessToken ? (
          watchlist.isLoading ? (
            <p className="mt-4 text-xs text-slate-400">Loading…</p>
          ) : watchlist.isError ? (
            <p className="mt-4 text-xs text-slate-400">
              Watchlist unavailable — the database may be unreachable.
            </p>
          ) : (watchlist.data?.items.length ?? 0) === 0 ? (
            <Placeholder
              title="Watchlist is empty"
              description="Add a token mint on the watchlist page to start tracking."
            />
          ) : (
            <div className="mt-4 space-y-1.5">
              {watchlist.data!.items.slice(0, 5).map((item) => (
                <Link
                  key={item.id}
                  href={`/token/${item.mint}`}
                  className="flex items-center gap-2 rounded-lg border border-slate-100 px-3 py-2 text-xs hover:bg-slate-50"
                >
                  <Star size={13} className="text-blue-500" />
                  <span className="font-mono text-[11px]">
                    {item.mint.slice(0, 8)}…{item.mint.slice(-6)}
                  </span>
                  <span className="ml-auto text-[10px] text-slate-400">
                    {new Date(item.addedAt).toLocaleDateString()}
                  </span>
                </Link>
              ))}
            </div>
          )
        ) : (
          <div className="mt-4">
            <Link href="/login" className="btn btn-outline !py-2 text-xs">
              Sign in to sync your watchlist
            </Link>
          </div>
        )}
      </Card>
    </Workspace>
  );
}

"use client";
import { useState } from "react";
import Link from "next/link";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Plus, Trash2 } from "lucide-react";
import { Workspace, PageHeading, Placeholder } from "@/components/workspace";
import { Card, Button } from "@/components/ui";
import { useAuth } from "@/lib/auth";
import { addWatchlistItem, getWatchlist, removeWatchlistItem } from "@/lib/api";
import { isSolanaAddress } from "@/lib/investigation-params";
import { useTokenMarket } from "@/lib/hooks";
import type { WatchlistItem } from "@/lib/api";

function fmtPrice(p: number | null): string {
  if (p == null) return "—";
  if (p < 0.01) return `$${p.toExponential(2)}`;
  return `$${p.toFixed(4)}`;
}

function WatchlistRow({ item, onRemove }: { item: WatchlistItem; onRemove: () => void }) {
  const market = useTokenMarket(item.mint);
  const price = market.data?.priceUsd ?? null;
  const change = market.data?.priceChange24hPct ?? null;
  return (
    <div className="grid grid-cols-[1fr_100px_100px_100px_35px] items-center border-b border-slate-50 px-5 py-4 text-xs">
      <Link
        href={`/token/${item.mint}`}
        className="truncate font-mono text-[11px] text-blue-700 hover:underline"
        title={item.mint}
      >
        {item.mint.slice(0, 8)}…{item.mint.slice(-6)}
      </Link>
      <span>{fmtPrice(price)}</span>
      <span className={change != null && change >= 0 ? "text-emerald-600" : change != null ? "text-red-500" : "text-slate-400"}>
        {change != null ? `${change >= 0 ? "+" : ""}${change.toFixed(2)}%` : "—"}
      </span>
      <span className="text-slate-400">{new Date(item.addedAt).toLocaleDateString()}</span>
      <button aria-label="Remove token" onClick={onRemove}>
        <Trash2 size={14} className="text-slate-400" />
      </button>
    </div>
  );
}

export default function Watchlist() {
  const { accessToken, loading: authLoading } = useAuth();
  const qc = useQueryClient();
  const [mint, setMint] = useState("");
  const [error, setError] = useState<string | null>(null);

  const { data, isLoading, isError } = useQuery({
    queryKey: ["watchlist"],
    queryFn: getWatchlist,
    enabled: Boolean(accessToken),
  });

  const add = useMutation({
    mutationFn: (m: string) => addWatchlistItem(m),
    onSuccess: () => {
      setMint("");
      setError(null);
      qc.invalidateQueries({ queryKey: ["watchlist"] });
    },
    onError: (e) => setError(e instanceof Error ? e.message : "Could not add token."),
  });

  const remove = useMutation({
    mutationFn: (id: string) => removeWatchlistItem(id),
    onSuccess: () => qc.invalidateQueries({ queryKey: ["watchlist"] }),
  });

  if (authLoading) {
    return (
      <Workspace>
        <PageHeading title="My Watchlist" description="Track your favorite Solana tokens." />
        <Placeholder title="Loading…" description="Restoring your session." />
      </Workspace>
    );
  }

  if (!accessToken) {
    return (
      <Workspace>
        <PageHeading title="My Watchlist" description="Track your favorite Solana tokens." />
        <Placeholder
          title="Sign in to view your watchlist"
          description="Your watchlist is stored to your account."
        />
        <p className="mt-3 text-xs">
          <Link className="font-semibold text-blue-600" href="/login">
            Sign in
          </Link>{" "}
          or{" "}
          <Link className="font-semibold text-blue-600" href="/signup">
            create an account
          </Link>
          .
        </p>
      </Workspace>
    );
  }

  const items = data?.items ?? [];

  return (
    <Workspace>
      <PageHeading
        title="My Watchlist"
        description="Track your favorite Solana tokens."
        action={
          <form
            className="flex min-w-0 items-center gap-2"
            onSubmit={(e) => {
              e.preventDefault();
              const v = mint.trim();
              if (!v) return;
              if (!isSolanaAddress(v)) {
                setError("Enter a valid Solana mint address.");
                return;
              }
              add.mutate(v);
            }}
          >
            <input
              className="field w-64 min-w-0 flex-1 sm:w-64"
              placeholder="Token mint address"
              value={mint}
              onChange={(e) => setMint(e.target.value)}
            />
            <Button type="submit" className="shrink-0 whitespace-nowrap">
              <Plus size={14} />
              Add Token
            </Button>
          </form>
        }
      />
      {error && (
        <p className="mb-3 rounded-lg border border-red-200 bg-red-50 px-3 py-2 text-xs text-red-700">
          {error}
        </p>
      )}
      {isLoading ? (
        <Placeholder title="Loading…" description="Fetching your watchlist." />
      ) : isError ? (
        <Placeholder
          title="Watchlist unavailable"
          description="Could not load your watchlist. The database may be unreachable."
        />
      ) : items.length === 0 ? (
        <Placeholder
          title="Your watchlist is empty"
          description="Paste a Solana mint address above to start tracking a token."
        />
      ) : (
        <Card className="overflow-hidden">
          <div className="grid grid-cols-[1fr_100px_100px_100px_35px] border-b border-slate-100 bg-slate-50 px-5 py-3 text-[10px] font-semibold text-slate-500">
            <span>Token</span>
            <span>Price</span>
            <span>Change</span>
            <span>Added</span>
            <span />
          </div>
          {items.map((item) => (
            <WatchlistRow key={item.id} item={item} onRemove={() => remove.mutate(item.id)} />
          ))}
        </Card>
      )}
    </Workspace>
  );
}

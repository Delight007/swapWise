"use client";
import { useState } from "react";
import { Plus, Trash2 } from "lucide-react";
import { Workspace, PageHeading, Placeholder } from "@/components/workspace";
import { Card, Button } from "@/components/ui";
export default function Watchlist() {
  const [items, setItems] = useState<string[]>([]);
  return (
    <Workspace>
      <PageHeading
        title="My Watchlist"
        description="Track your favorite Solana tokens."
        action={
          <Button
            onClick={() => {
              const v = prompt("Enter a token symbol or mint address");
              if (v) setItems((x) => [...x, v]);
            }}
          >
            <Plus size={14} />
            Add Token
          </Button>
        }
      />
      {items.length === 0 ? (
        <Placeholder
          title="Your watchlist is empty"
          description="Tokens you choose to track will appear here. Add a token to begin. You can remove it at any time."
        />
      ) : (
        <Card className="overflow-hidden">
          <div className="grid grid-cols-[1fr_100px_100px_100px_35px] border-b border-slate-100 bg-slate-50 px-5 py-3 text-[10px] font-bold text-slate-500">
            <span>Token</span>
            <span>Price</span>
            <span>Change</span>
            <span>Added</span>
            <span />
          </div>
          {items.map((x, i) => (
            <div
              key={`${x}-${i}`}
              className="grid grid-cols-[1fr_100px_100px_100px_35px] items-center border-b border-slate-50 px-5 py-4 text-xs"
            >
              <b>{x}</b>
              <span className="text-slate-400">Unavailable</span>
              <span className="text-slate-400">—</span>
              <span className="text-slate-400">Just now</span>
              <button
                aria-label="Remove token"
                onClick={() => setItems((a) => a.filter((_, j) => j !== i))}
              >
                <Trash2 size={14} className="text-slate-400" />
              </button>
            </div>
          ))}
        </Card>
      )}
      <p className="mt-3 text-[10px] text-slate-400">
        Watchlist is local demo state only. Account persistence is not connected.
      </p>
    </Workspace>
  );
}

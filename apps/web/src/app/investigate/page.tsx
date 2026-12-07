"use client";
import { useState } from "react";
import { Search, Flame, Coins, Globe2, type LucideIcon } from "lucide-react";
import { Workspace, PageHeading } from "@/components/workspace";
import { Card } from "@/components/ui";
const categories = ["DeFi", "Meme", "AI", "Gaming", "Social"];
export default function Investigate() {
  const [q, setQ] = useState("");
  const [error, setError] = useState("");
  return (
    <Workspace>
      <PageHeading
        title="Explore Solana Tokens"
        description="Find and research any token on Solana."
      />
      <div className="relative overflow-hidden rounded-2xl border border-blue-100 bg-gradient-to-r from-white via-blue-50 to-blue-100/70 p-6 md:p-8">
        <div className="relative z-10 max-w-2xl">
          <span className="eyebrow">Token Discovery</span>
          <h2 className="mt-3 text-2xl font-extrabold">What token are you researching?</h2>
          <p className="mt-2 text-xs text-slate-500">
            Search by token name, symbol or Solana mint address.
          </p>
          <form
            className="mt-5 flex gap-2 rounded-xl border border-blue-100 bg-white p-1.5 shadow-sm"
            onSubmit={(e) => {
              e.preventDefault();
              if (q.trim())
                setError("Search API is not connected yet. No token results have been fabricated.");
            }}
          >
            <Search className="ml-2 mt-2 text-slate-400" size={17} />
            <input
              value={q}
              onChange={(e) => {
                setQ(e.target.value);
                setError("");
              }}
              className="min-w-0 flex-1 px-2 py-2 text-xs outline-none"
              placeholder="Search by token name or mint address..."
            />
            <button className="btn btn-primary !rounded-lg !px-4 !py-2">
              <Search size={15} />
            </button>
          </form>
          {error && <p className="mt-2 text-xs text-amber-700">{error}</p>}
        </div>
        <div className="absolute -right-5 -top-12 hidden h-64 w-64 rounded-full border-[30px] border-blue-200/50 md:block" />
        <div className="absolute right-16 top-16 hidden h-24 w-24 rounded-3xl bg-gradient-to-br from-cyan-300 to-indigo-500 opacity-70 shadow-xl rotate-12 md:block" />
      </div>
      <div className="mt-7">
        <h3 className="text-sm font-bold">Popular Categories</h3>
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
          <h3 className="text-sm font-bold">Trending Tokens</h3>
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
        Token discovery is a UI preview. Live token search will be connected to the backend API.
      </p>
    </Workspace>
  );
}

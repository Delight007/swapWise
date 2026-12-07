import Link from "next/link";
import {
  ArrowLeft,
  ShieldCheck,
  Star,
  Activity,
  Users,
  Droplets,
  type LucideIcon,
} from "lucide-react";
import { Workspace, PageHeading, MiniChart } from "@/components/workspace";
import { Card } from "@/components/ui";
export default async function TokenPage({ params }: { params: Promise<{ mint: string }> }) {
  const { mint } = await params;
  return (
    <Workspace>
      <Link
        href="/investigate"
        className="mb-5 inline-flex items-center gap-2 text-xs font-semibold text-slate-500"
      >
        <ArrowLeft size={14} />
        Back to Search
      </Link>
      <PageHeading
        title="Token Investigation"
        description={`Mint address: ${mint}`}
        action={
          <button className="btn btn-primary">
            <Star size={14} />
            Add to Watchlist
          </button>
        }
      />
      <div className="mb-4 flex flex-wrap gap-5 border-b border-blue-100 text-xs font-semibold">
        <span className="border-b-2 border-blue-600 pb-3 text-blue-600">Overview</span>
        <span className="pb-3 text-slate-400">Risk & Security</span>
        <span className="pb-3 text-slate-400">Liquidity</span>
        <span className="pb-3 text-slate-400">Holders</span>
        <span className="pb-3 text-slate-400">Activity</span>
      </div>
      <div className="grid gap-4 lg:grid-cols-[1.4fr_1fr]">
        <Card className="p-5">
          <div className="flex items-center gap-3">
            <div className="grid h-11 w-11 place-items-center rounded-full bg-emerald-50 text-emerald-600">
              <ShieldCheck size={23} />
            </div>
            <div>
              <h2 className="text-base font-bold">Token details unavailable</h2>
              <p className="text-[11px] text-slate-400">Awaiting verified provider response</p>
            </div>
          </div>
          <div className="mt-5">
            <MiniChart />
          </div>
          <div className="mt-3 grid grid-cols-3 gap-2">
            {["1D", "1W", "1M"].map((x) => (
              <button key={x} className="rounded-lg bg-slate-50 py-2 text-[10px] text-slate-400">
                {x}
              </button>
            ))}
          </div>
        </Card>
        <Card className="p-5">
          <h3 className="text-sm font-bold">Key Metrics</h3>
          {[
            ["Mint Authority", "Unavailable"],
            ["Freeze Authority", "Unavailable"],
            ["Liquidity", "Unavailable"],
            ["Holders", "Unavailable"],
          ].map(([a, b]) => (
            <div key={a} className="flex justify-between border-b border-slate-100 py-3 text-xs">
              <span className="text-slate-500">{a}</span>
              <b>{b}</b>
            </div>
          ))}
        </Card>
      </div>
      <div className="mt-4 rounded-xl border border-blue-100 bg-blue-50/70 p-4 text-xs text-blue-800">
        <ShieldCheck className="mr-2 inline" size={16} />
        No security conclusion is available until the token data has been retrieved and verified.
      </div>
      <div className="mt-4 grid gap-3 sm:grid-cols-3">
        {(
          [
            [Activity, "Risk & Security"],
            [Droplets, "Liquidity"],
            [Users, "Holders"],
          ] as const
        ).map(([Icon, label]: readonly [LucideIcon, string]) => (
          <Card key={label} className="p-4">
            <Icon className="mb-2 text-blue-600" size={18} />
            <b className="block text-xs">{label}</b>
            <span className="mt-1 block text-[10px] text-slate-400">Data unavailable</span>
          </Card>
        ))}
      </div>
    </Workspace>
  );
}

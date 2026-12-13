import {
  ArrowRight,
  Search,
  Star,
  ShieldCheck,
  Clock3,
  Database,
  type LucideIcon,
} from "lucide-react";
import Link from "next/link";
import { Workspace, PageHeading } from "@/components/workspace";
import { Card } from "@/components/ui";
export default function Overview() {
  return (
    <Workspace>
      <PageHeading
        title="Market Overview"
        description="Stay informed with Solana market research insights."
      />
      <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
        {(
          [
            ["Tokens Tracked", "—", Star],
            ["Investigations", "—", Search],
            ["Data Sources", "—", Database],
            ["Last Updated", "—", Clock3],
          ] as const
        ).map(([label, value, Icon]: readonly [string, string, LucideIcon]) => (
          <Card key={label} className="p-4">
            <div className="flex items-center justify-between text-xs text-slate-500">
              <span>{label}</span>
              <Icon size={15} />
            </div>
            <b className="mt-3 block font-semibold text-2xl">{value}</b>
            <small className="text-[10px] text-slate-400">No account data yet</small>
          </Card>
        ))}
      </div>
      <div className="mt-4 grid gap-4 xl:grid-cols-[1fr_270px]">
        <Card className="p-5">
          <div className="mb-4 flex items-center justify-between">
            <div>
              <h2 className="text-sm font-semibold">Market Activity</h2>
              <p className="mt-1 text-[11px] text-slate-400">
                Market chart will appear when a data provider is connected.
              </p>
            </div>
            <span className="rounded-full bg-slate-100 px-2 py-1 text-[10px] text-slate-500">
              No live feed
            </span>
          </div>
          <div className="grid h-40 place-items-center rounded-xl border border-dashed border-slate-200 text-xs text-slate-400">
            Market data unavailable
          </div>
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
            <h2 className="text-sm font-semibold">Recently Investigated</h2>
            <p className="mt-1 text-[11px] text-slate-400">
              Your recent token research will appear here.
            </p>
          </div>
          <Link href="/investigate" className="text-xs font-semibold text-blue-600">
            Explore <ArrowRight className="inline" size={13} />
          </Link>
        </div>
        <div className="mt-5 grid min-h-20 place-items-center rounded-xl bg-slate-50 text-xs text-slate-400">
          No investigations yet
        </div>
      </Card>
    </Workspace>
  );
}

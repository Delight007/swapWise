import { Workspace, PageHeading, Placeholder } from "@/components/workspace";
export default function ActivityPage() {
  return (
    <Workspace>
      <PageHeading
        title="Activity History"
        description="Review your recent activity across SwapWise."
      />
      <div className="mb-5 flex flex-wrap gap-2">
        {["All", "Investigations", "Watchlist", "Settings"].map((x, i) => (
          <button
            key={x}
            className={`rounded-lg px-4 py-2 text-xs font-semibold ${i === 0 ? "bg-blue-600 text-white" : "border border-slate-200 bg-white text-slate-500"}`}
          >
            {x}
          </button>
        ))}
      </div>
      <Placeholder
        title="No activity yet"
        description="Your investigations, watchlist updates and account activity will appear here once you start using SwapWise."
      />
    </Workspace>
  );
}

import { PageHeader } from "@/components/ui/page-header";
import { Card, CardBody } from "@/components/ui/card";
import { EmptyState } from "@/components/ui/feedback";
import { buttonClass } from "@/components/ui/button";
import Link from "next/link";

const METRICS = [
  { label: "Investigations", value: "—" },
  { label: "Watchlist tokens", value: "—" },
  { label: "Recent activity", value: "—" },
];

export default function OverviewPage() {
  return (
    <>
      <PageHeader title="Overview" description="Your research activity at a glance." />
      <div className="grid gap-4 sm:grid-cols-3">
        {METRICS.map((m) => (
          <Card key={m.label}>
            <CardBody>
              <p className="text-sm text-sw-muted">{m.label}</p>
              <p className="mt-1 text-2xl font-bold text-sw-ink">{m.value}</p>
            </CardBody>
          </Card>
        ))}
      </div>
      <div className="mt-6">
        <EmptyState
          title="No activity yet"
          description="Investigate your first token to see metrics, recent activity and quick actions here. Market data will appear once connected — nothing on this page is sample data."
          action={
            <Link href="/investigate" className={buttonClass("primary", "sm")}>
              Investigate a token
            </Link>
          }
        />
      </div>
    </>
  );
}

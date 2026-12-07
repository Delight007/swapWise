import { PageHeader } from "@/components/ui/page-header";
import { EmptyState } from "@/components/ui/feedback";
import { Activity } from "lucide-react";

export default function ActivityPage() {
  return (
    <>
      <PageHeader
        title="Activity"
        description="Your investigation history. Requires sign-in — coming soon."
      />
      <EmptyState
        icon={<Activity className="h-5 w-5" aria-hidden />}
        title="No activity yet"
        description="Past investigations and saved reports will appear here once authentication and history are enabled."
      />
    </>
  );
}

import { PageHeader } from "@/components/ui/page-header";
import { EmptyState } from "@/components/ui/feedback";
import { Settings } from "lucide-react";

export default function SettingsPage() {
  return (
    <>
      <PageHeader title="Settings" description="Profile and preferences — coming soon." />
      <EmptyState
        icon={<Settings className="h-5 w-5" aria-hidden />}
        title="Settings aren't available yet"
        description="Profile, watchlist preferences and notification settings will live here once authentication is implemented."
      />
    </>
  );
}

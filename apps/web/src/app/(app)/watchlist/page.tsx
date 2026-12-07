import { PageHeader } from "@/components/ui/page-header";
import { EmptyState } from "@/components/ui/feedback";
import { Star } from "lucide-react";

export default function WatchlistPage() {
  return (
    <>
      <PageHeader
        title="Watchlist"
        description="Tokens you're tracking. Requires sign-in — coming soon."
      />
      <EmptyState
        icon={<Star className="h-5 w-5" aria-hidden />}
        title="Your watchlist is empty"
        description="Save tokens from any investigation report to monitor them here. Watchlists require an account and will be available once authentication ships."
      />
    </>
  );
}

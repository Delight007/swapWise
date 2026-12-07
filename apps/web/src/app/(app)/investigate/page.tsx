import { PageHeader } from "@/components/ui/page-header";
import { EmptyState } from "@/components/ui/feedback";
import { SearchInput } from "@/components/ui/search-input";
import { Card, CardBody } from "@/components/ui/card";

export default function InvestigatePage() {
  return (
    <>
      <PageHeader
        title="Investigate"
        description="Search a Solana token by name, symbol or mint address to build an evidence-based report."
      />
      <Card>
        <CardBody className="py-8">
          <div className="mx-auto max-w-xl">
            <SearchInput
              aria-label="Token search"
              placeholder="Paste a mint address or search by name…"
            />
            <p className="mt-3 text-center text-xs text-sw-faint">
              Token search connects to the SwapWise API — coming in a later phase.
            </p>
          </div>
          <div className="mt-8">
            <EmptyState
              title="No investigation yet"
              description="Search results and token reports will appear here once market data integration is enabled. Anonymous investigations are planned with rate limiting."
            />
          </div>
        </CardBody>
      </Card>
    </>
  );
}

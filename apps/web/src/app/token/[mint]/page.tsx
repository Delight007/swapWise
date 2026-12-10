import { TokenInvestigation } from "@/components/token/token-investigation";

export default async function TokenPage({ params }: { params: Promise<{ mint: string }> }) {
  const { mint } = await params;
  return <TokenInvestigation mint={mint} />;
}

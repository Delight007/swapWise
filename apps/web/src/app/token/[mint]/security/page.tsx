import Link from "next/link";
import { ArrowLeft, ShieldCheck, CheckCircle2, AlertCircle, Database, Clock3 } from "lucide-react";
import { Workspace, PageHeading } from "@/components/workspace";
import { Card } from "@/components/ui";
export default async function SecurityPage({ params }: { params: Promise<{ mint: string }> }) {
  const { mint } = await params;
  return (
    <Workspace>
      <Link
        href={`/token/${encodeURIComponent(mint)}`}
        className="mb-5 inline-flex items-center gap-2 text-xs font-semibold text-slate-500"
      >
        <ArrowLeft size={14} />
        Back to Token
      </Link>
      <PageHeading
        title="Risk & Security"
        description="Review available on-chain security evidence for this token."
      />
      <div className="mb-5 flex flex-wrap gap-5 border-b border-blue-100 text-xs font-semibold">
        <Link href={`/token/${encodeURIComponent(mint)}`} className="pb-3 text-slate-400">
          Overview
        </Link>
        <span className="border-b-2 border-blue-600 pb-3 text-blue-600">Risk & Security</span>
        <span className="pb-3 text-slate-400">Liquidity</span>
        <span className="pb-3 text-slate-400">Holders</span>
        <span className="pb-3 text-slate-400">Activity</span>
      </div>
      <div className="grid gap-4 lg:grid-cols-[1.15fr_1fr]">
        <Card className="p-5">
          <div className="flex items-center gap-3">
            <div className="grid h-12 w-12 place-items-center rounded-2xl bg-blue-50 text-blue-600">
              <ShieldCheck size={25} />
            </div>
            <div>
              <p className="text-xs text-slate-500">Risk Assessment</p>
              <h2 className="mt-1 text-xl font-extrabold">Assessment unavailable</h2>
            </div>
          </div>
          <p className="mt-4 text-xs leading-5 text-slate-500">
            A risk conclusion will only be displayed after the required token and liquidity evidence
            has been retrieved and validated.
          </p>
          <div className="mt-5 h-2 rounded-full bg-slate-100" />
          <div className="mt-2 text-[10px] text-slate-400">No risk score calculated</div>
        </Card>
        <Card className="p-5">
          <h3 className="text-sm font-bold">Security Details</h3>
          {[
            ["Mint Authority", "Unavailable"],
            ["Freeze Authority", "Unavailable"],
            ["Token Program", "Unavailable"],
            ["Mutable Metadata", "Unavailable"],
          ].map(([a, b]) => (
            <div
              key={a}
              className="flex items-center justify-between border-b border-slate-100 py-3 text-xs"
            >
              <span className="text-slate-500">{a}</span>
              <span className="font-semibold text-slate-400">{b}</span>
            </div>
          ))}
        </Card>
      </div>
      <div className="mt-4 grid gap-4 md:grid-cols-2">
        <Card className="p-5">
          <h3 className="text-sm font-bold">Risk Factors</h3>
          <div className="mt-4 flex items-start gap-3 rounded-xl bg-slate-50 p-3">
            <AlertCircle className="mt-0.5 text-slate-400" size={17} />
            <div>
              <b className="text-xs">No assessment available</b>
              <p className="mt-1 text-[11px] leading-5 text-slate-500">
                The application has not yet received enough verified evidence to identify or rule
                out risk factors.
              </p>
            </div>
          </div>
        </Card>
        <Card className="p-5">
          <h3 className="text-sm font-bold">Data Source</h3>
          <div className="mt-4 flex items-start gap-3">
            <Database className="text-blue-600" size={18} />
            <div>
              <b className="text-xs">Source not connected</b>
              <p className="mt-1 text-[11px] text-slate-500">
                Provider provenance will be shown here when data is available.
              </p>
            </div>
          </div>
          <div className="mt-4 flex items-center gap-2 text-[10px] text-slate-400">
            <Clock3 size={13} />
            Last updated: unavailable
          </div>
        </Card>
      </div>
      <div className="mt-4 rounded-xl border border-blue-100 bg-blue-50/70 p-4 text-xs text-blue-800">
        <CheckCircle2 className="mr-2 inline" size={15} />
        SwapWise will distinguish verified facts, calculated indicators and unavailable data. It
        will not invent a safety rating.
      </div>
    </Workspace>
  );
}

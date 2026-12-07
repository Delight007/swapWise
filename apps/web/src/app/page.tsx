import Link from "next/link";
import { ArrowRight, BarChart3, FileSearch, ShieldCheck, Search, Wallet } from "lucide-react";

import { buttonClass } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { Logo } from "@/components/layout/sidebar";

const FEATURES = [
  {
    icon: FileSearch,
    title: "Token research, consolidated",
    description:
      "Identity, authorities, liquidity and market data gathered into one evidence-based report — no tab-hopping across explorers.",
  },
  {
    icon: ShieldCheck,
    title: "Risk signals, not guesses",
    description:
      "Mint and freeze authorities, liquidity depth and data-quality labels shown transparently. No composite safety score, no hype.",
  },
  {
    icon: BarChart3,
    title: "Understand every swap",
    description:
      "See the real route, fees, price impact and minimum output for your exact trade before you sign anything.",
  },
];

const TRUST_ITEMS = [
  "Data provenance on every figure",
  "Quotes only — never executes swaps",
  "No custody, no seed phrases",
];

export default function LandingPage() {
  return (
    <div className="min-h-screen bg-sw-bg">
      {/* Nav */}
      <header className="sticky top-0 z-40 border-b border-sw-border bg-sw-surface/90 backdrop-blur">
        <div className="mx-auto flex h-16 max-w-6xl items-center justify-between px-4 md:px-6">
          <Logo />
          <nav className="hidden items-center gap-6 text-sm font-medium text-sw-muted md:flex">
            <a href="#features" className="hover:text-sw-ink">
              Features
            </a>
            <a href="#research" className="hover:text-sw-ink">
              Research
            </a>
          </nav>
          <div className="flex items-center gap-2">
            <Link href="/login" className={buttonClass("ghost", "sm")}>
              Sign in
            </Link>
            <Link href="/signup" className={buttonClass("primary", "sm")}>
              Get started
            </Link>
          </div>
        </div>
      </header>

      {/* Hero */}
      <section className="mx-auto max-w-6xl px-4 pb-16 pt-16 md:px-6 md:pt-24">
        <div className="grid items-center gap-12 lg:grid-cols-2">
          <div>
            <h1 className="text-4xl font-bold tracking-tight text-sw-ink md:text-5xl">
              Understand before you swap.
            </h1>
            <p className="mt-4 max-w-lg text-lg text-sw-muted">
              SwapWise turns fragmented Solana data into one clear, evidence-based research report —
              so you can evaluate any token or trade with confidence.
            </p>
            <div className="mt-8 flex flex-wrap items-center gap-3">
              <Link href="/investigate" className={buttonClass("primary", "lg")}>
                <Search className="h-4 w-4" aria-hidden />
                Investigate a token
              </Link>
              <Link href="#features" className={buttonClass("secondary", "lg")}>
                How it works
                <ArrowRight className="h-4 w-4" aria-hidden />
              </Link>
            </div>
            <ul className="mt-8 flex flex-wrap gap-x-6 gap-y-2">
              {TRUST_ITEMS.map((item) => (
                <li key={item} className="flex items-center gap-1.5 text-sm text-sw-muted">
                  <ShieldCheck className="h-4 w-4 text-sw-success" aria-hidden />
                  {item}
                </li>
              ))}
            </ul>
          </div>

          {/* Product preview — illustrative shell, clearly not live data */}
          <div className="relative">
            <Card className="p-5 shadow-sw-lg">
              <div className="flex items-center justify-between border-b border-sw-border pb-3">
                <div className="flex items-center gap-2">
                  <span className="h-8 w-8 rounded-full bg-sw-primary-soft" />
                  <div>
                    <p className="text-sm font-semibold text-sw-ink">Token report</p>
                    <p className="text-xs text-sw-muted">Illustrative preview</p>
                  </div>
                </div>
                <span className="rounded-full bg-sw-warning-soft px-2.5 py-0.5 text-xs font-medium text-sw-warning">
                  Sample data
                </span>
              </div>
              <div className="mt-4 space-y-3">
                {["Identity & authorities", "Liquidity & market", "Quote breakdown"].map(
                  (label) => (
                    <div
                      key={label}
                      className="flex items-center justify-between rounded-sw-md border border-sw-border px-3 py-2.5"
                    >
                      <span className="text-sm text-sw-ink">{label}</span>
                      <span className="text-xs text-sw-faint">Pending</span>
                    </div>
                  ),
                )}
              </div>
            </Card>
          </div>
        </div>
      </section>

      {/* Features */}
      <section id="features" className="border-t border-sw-border bg-sw-surface">
        <div className="mx-auto max-w-6xl px-4 py-16 md:px-6 md:py-20">
          <div className="mx-auto max-w-2xl text-center">
            <h2 className="text-2xl font-bold tracking-tight text-sw-ink md:text-3xl">
              Research-first token intelligence
            </h2>
            <p className="mt-3 text-sw-muted">
              Built for people who want the facts before they trade — not another hype feed.
            </p>
          </div>
          <div className="mt-10 grid gap-6 md:grid-cols-3">
            {FEATURES.map(({ icon: Icon, title, description }) => (
              <Card key={title} className="p-6">
                <div className="mb-4 flex h-10 w-10 items-center justify-center rounded-sw-md bg-sw-primary-soft text-sw-primary">
                  <Icon className="h-5 w-5" aria-hidden />
                </div>
                <h3 className="text-base font-semibold text-sw-ink">{title}</h3>
                <p className="mt-2 text-sm leading-relaxed text-sw-muted">{description}</p>
              </Card>
            ))}
          </div>
        </div>
      </section>

      {/* Research explainer */}
      <section id="research" className="mx-auto max-w-6xl px-4 py-16 md:px-6 md:py-20">
        <div className="grid items-center gap-10 lg:grid-cols-2">
          <div>
            <h2 className="text-2xl font-bold tracking-tight text-sw-ink md:text-3xl">
              Transparency is the product
            </h2>
            <p className="mt-4 text-sw-muted">
              Every figure in a SwapWise report carries its source, timestamp and data-quality label
              — verified, calculated, estimated, stale or unavailable. When data is missing, we say
              so instead of guessing.
            </p>
            <ul className="mt-6 space-y-3">
              {[
                "On-chain facts verified via Solana RPC",
                "Market data via licensed providers, cited per report",
                "Quotes are expected outputs, never guarantees",
              ].map((item) => (
                <li key={item} className="flex items-start gap-2.5 text-sm text-sw-ink">
                  <Wallet className="mt-0.5 h-4 w-4 shrink-0 text-sw-primary" aria-hidden />
                  {item}
                </li>
              ))}
            </ul>
          </div>
          <Card className="p-6">
            <p className="text-xs font-semibold uppercase tracking-wide text-sw-faint">
              Example evidence row
            </p>
            <div className="mt-3 space-y-2">
              {[
                ["Mint authority", "Revoked", "Verified"],
                ["Liquidity (USD)", "Unavailable", "Unavailable"],
                ["Price impact", "—", "Awaiting quote"],
              ].map(([label, value, quality]) => (
                <div
                  key={label}
                  className="flex items-center justify-between rounded-sw-md border border-sw-border px-3 py-2.5 text-sm"
                >
                  <span className="text-sw-muted">{label}</span>
                  <span className="flex items-center gap-2">
                    <span className="font-medium text-sw-ink">{value}</span>
                    <span className="rounded-full bg-sw-surface-soft px-2 py-0.5 text-xs text-sw-muted">
                      {quality}
                    </span>
                  </span>
                </div>
              ))}
            </div>
            <p className="mt-4 text-xs text-sw-faint">
              Illustrative layout — no live market data is shown.
            </p>
          </Card>
        </div>
      </section>

      {/* CTA */}
      <section className="border-t border-sw-border bg-sw-primary-soft/50">
        <div className="mx-auto max-w-6xl px-4 py-16 text-center md:px-6">
          <h2 className="text-2xl font-bold tracking-tight text-sw-ink md:text-3xl">
            Your next swap, understood first.
          </h2>
          <p className="mx-auto mt-3 max-w-xl text-sw-muted">
            Paste a token address or describe what you want to trade — get a clear report before you
            sign.
          </p>
          <div className="mt-8 flex justify-center">
            <Link href="/investigate" className={buttonClass("primary", "lg")}>
              Start investigating
            </Link>
          </div>
        </div>
      </section>

      {/* Footer */}
      <footer className="border-t border-sw-border bg-sw-surface">
        <div className="mx-auto flex max-w-6xl flex-col items-center justify-between gap-4 px-4 py-8 text-sm text-sw-muted md:flex-row md:px-6">
          <Logo />
          <p>© {new Date().getFullYear()} SwapWise. Research tool — not financial advice.</p>
          <div className="flex gap-4">
            <Link href="/login" className="hover:text-sw-ink">
              Sign in
            </Link>
            <Link href="/signup" className="hover:text-sw-ink">
              Create account
            </Link>
          </div>
        </div>
      </footer>
    </div>
  );
}

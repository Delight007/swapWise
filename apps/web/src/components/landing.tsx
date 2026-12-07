import Image from "next/image";
import {
  ArrowRight,
  Search,
  ShieldCheck,
  Zap,
  FileSearch,
  BarChart3,
  CheckCircle2,
  Activity,
} from "lucide-react";
import Link from "next/link";
import { Button, Card } from "./ui";
const features = [
  {
    icon: FileSearch,
    title: "Token research, consolidated",
    desc: "Identity, authorities, liquidity and market data gathered into one evidence-based report — no tab-hopping across explorers.",
    tone: "blue",
  },
  {
    icon: ShieldCheck,
    title: "Risk signals, not guesses",
    desc: "Mint and freeze authorities, liquidity depth and data-quality labels shown transparently. No hype.",
    tone: "green",
  },
  {
    icon: BarChart3,
    title: "Understand every swap",
    desc: "See the route, fees, price impact and minimum output for your trade before you sign anything.",
    tone: "violet",
  },
];
export function Landing() {
  return (
    <main className="app-bg min-h-screen overflow-hidden">
      <header className="sticky top-0 z-30 border-b border-blue-100/70 bg-white/80 backdrop-blur-xl">
        <div className="mx-auto flex h-[70px] max-w-6xl items-center justify-between px-5">
          <Link href="/" className="flex items-center gap-2 text-xl font-extrabold tracking-tight">
            <span className="grid h-8 w-8 place-items-center rounded-full bg-blue-600 text-white">
              <ArrowRight size={19} />
            </span>
            SwapWise
          </Link>
          <nav className="hidden items-center gap-8 text-xs font-semibold text-slate-600 md:flex">
            <a href="#features">Features</a>
            <a href="#research">Security</a>
            <a href="#research">Resources</a>
            <a href="#about">About</a>
          </nav>
          <div className="flex gap-2">
            <Button href="/login" variant="outline" className="!px-4 !py-2">
              Sign In
            </Button>
            <Button href="/signup" className="!px-4 !py-2">
              Get Started <ArrowRight size={14} />
            </Button>
          </div>
        </div>
      </header>
      <section className="relative mx-auto grid max-w-6xl items-center gap-3 px-5 pb-9 pt-12 md:min-h-[510px] md:grid-cols-[.92fr_1.08fr] md:pt-14">
        <div className="relative z-10">
          <span className="eyebrow">
            <Activity size={13} /> Solana Token Research Platform
          </span>
          <h1 className="mt-5 max-w-xl text-[43px] font-extrabold leading-[1.04] tracking-[-.045em] text-[#101a3b] md:text-[58px]">
            Research Smarter.
            <br />
            <span className="text-blue-600">Trade Safer.</span>
          </h1>
          <p className="mt-5 max-w-lg text-[16px] leading-7 text-slate-600">
            Explore, analyze and verify Solana tokens with professional-grade insights.
          </p>
          <div className="mt-7 flex flex-wrap gap-3">
            <Button href="/investigate" className="!rounded-full !px-6 !py-3">
              <Search size={16} />
              Start Exploring <ArrowRight size={15} />
            </Button>
            <Button href="#features" variant="outline" className="!rounded-full !px-6 !py-3">
              Learn More <ArrowRight size={15} />
            </Button>
          </div>
          <div className="mt-9 grid max-w-[520px] grid-cols-3 gap-3">
            <div className="flex gap-2">
              <Zap className="mt-1 text-blue-600" size={19} />
              <div>
                <b className="block text-xs">Real-Time Data</b>
                <small className="text-[10px] text-slate-500">From Trusted Sources</small>
              </div>
            </div>
            <div className="flex gap-2 border-l border-blue-100 pl-3">
              <ShieldCheck className="mt-1 text-blue-600" size={19} />
              <div>
                <b className="block text-xs">Advanced Risk</b>
                <small className="text-[10px] text-slate-500">Analysis</small>
              </div>
            </div>
            <div className="flex gap-2 border-l border-blue-100 pl-3">
              <CheckCircle2 className="mt-1 text-blue-600" size={19} />
              <div>
                <b className="block text-xs">Transparent</b>
                <small className="text-[10px] text-slate-500">Methodology</small>
              </div>
            </div>
          </div>
        </div>
        <div className="relative mx-auto h-[300px] w-full max-w-[590px] md:h-[430px]">
          <div className="absolute inset-8 rounded-full bg-blue-300/25 blur-[65px]" />
          <Image
            src="/images/landing/solana-hero-art.webp"
            alt="Floating Solana coin surrounded by glowing blue orbital rings"
            fill
            priority
            sizes="(max-width: 768px) 100vw, 55vw"
            className="object-contain"
          />
        </div>
      </section>
      <section id="features" className="border-y border-blue-100/70 bg-white/75 px-5 py-12">
        <div className="mx-auto max-w-6xl">
          <div className="mb-7 text-center">
            <span className="eyebrow">Why SwapWise?</span>
            <h2 className="mt-3 text-2xl font-extrabold tracking-tight md:text-3xl">
              Research-First Token Intelligence
            </h2>
            <p className="mt-2 text-sm text-slate-500">
              Get the facts, not the hype. Make informed decisions with confidence.
            </p>
          </div>
          <div className="grid gap-4 md:grid-cols-3">
            {features.map(({ icon: Icon, title, desc, tone }) => (
              <Card key={title} className="flex gap-4 p-5">
                <div
                  className={`grid h-14 w-14 shrink-0 place-items-center rounded-2xl ${tone === "blue" ? "bg-blue-100 text-blue-600" : tone === "green" ? "bg-emerald-100 text-emerald-600" : "bg-violet-100 text-violet-600"}`}
                >
                  <Icon size={25} />
                </div>
                <div>
                  <h3 className="text-sm font-bold">{title}</h3>
                  <p className="mt-2 text-xs leading-5 text-slate-500">{desc}</p>
                </div>
                <ArrowRight className="ml-auto mt-1 shrink-0 text-slate-400" size={16} />
              </Card>
            ))}
          </div>
        </div>
      </section>
      <section
        id="research"
        className="mx-auto grid max-w-6xl items-center gap-10 px-5 py-14 md:grid-cols-[.75fr_1.25fr] md:py-20"
      >
        <div>
          <span className="eyebrow">Transparency First</span>
          <h2 className="mt-4 text-3xl font-extrabold leading-tight tracking-tight">
            Transparency is
            <br />
            the product
          </h2>
          <p className="mt-4 text-sm leading-6 text-slate-600">
            Every figure in a SwapWise report carries its source, timestamp and data-quality label —
            verified, calculated, estimated, stale or unavailable.
          </p>
          <ul className="mt-5 space-y-3 text-xs font-medium text-slate-700">
            {[
              "On-chain facts verified via Solana RPC",
              "Market data sourced from providers",
              "Quotes are expected outputs, never guarantees",
            ].map((x) => (
              <li key={x} className="flex items-center gap-2">
                <CheckCircle2 className="text-blue-600" size={16} />
                {x}
              </li>
            ))}
          </ul>
        </div>
        <Card className="overflow-hidden p-4 md:p-5">
          <div className="flex items-center gap-2 border-b border-blue-50 pb-3">
            <span className="grid h-7 w-7 place-items-center rounded-full bg-blue-600 text-white">
              <ArrowRight size={15} />
            </span>
            <b className="text-xs">SwapWise</b>
            <span className="ml-auto text-[10px] text-slate-400">
              Illustrative interface preview
            </span>
          </div>
          <div className="grid gap-3 pt-4 md:grid-cols-[130px_1fr]">
            <aside className="hidden space-y-3 border-r border-blue-50 pr-3 text-[11px] text-slate-500 md:block">
              {["Overview", "Investigate", "Watchlist", "Activity", "Settings"].map((x, i) => (
                <div
                  key={x}
                  className={`rounded-lg px-2 py-2 ${i === 0 ? "bg-blue-50 font-bold text-blue-600" : ""}`}
                >
                  {x}
                </div>
              ))}
            </aside>
            <div>
              <div className="flex items-center justify-between">
                <div>
                  <p className="text-xs font-bold">Token Overview</p>
                  <p className="mt-1 text-[11px] text-slate-500">
                    Sample token · illustrative only
                  </p>
                </div>
                <span className="rounded-full bg-blue-50 px-2 py-1 text-[10px] text-blue-600">
                  Preview
                </span>
              </div>
              <div className="mt-4 flex h-28 items-end gap-1 rounded-xl bg-gradient-to-b from-blue-50 to-white p-3">
                {[
                  25, 35, 30, 46, 40, 55, 47, 65, 57, 74, 66, 78, 69, 84, 72, 88, 76, 91, 80, 96,
                ].map((h, i) => (
                  <span
                    key={i}
                    className="flex-1 rounded-t-sm bg-blue-400/70"
                    style={{ height: `${h}%` }}
                  />
                ))}
              </div>
              <div className="mt-3 grid grid-cols-3 gap-2">
                {[
                  ["Mint authority", "Unavailable"],
                  ["Liquidity", "Unavailable"],
                  ["Data quality", "Pending"],
                ].map(([a, b]) => (
                  <div key={a} className="rounded-xl border border-blue-100 p-3">
                    <small className="block text-[10px] text-slate-400">{a}</small>
                    <b className="mt-1 block text-xs">{b}</b>
                  </div>
                ))}
              </div>
            </div>
          </div>
        </Card>
      </section>
      <section
        id="about"
        className="mx-5 mb-8 rounded-2xl border border-blue-100 bg-gradient-to-r from-blue-50 via-white to-blue-100/80 px-5 py-8 md:mx-auto md:flex md:max-w-6xl md:items-center md:justify-between md:px-10"
      >
        <div>
          <h2 className="text-xl font-extrabold">Your next swap, understood first.</h2>
          <p className="mt-2 text-sm text-slate-600">
            Paste a token address — get a clear report before you sign.
          </p>
        </div>
        <Button href="/investigate" className="mt-5 !rounded-full md:mt-0">
          <Search size={15} />
          Start Investigating <ArrowRight size={15} />
        </Button>
      </section>
      <footer className="border-t border-blue-100 bg-white/80 px-5 py-6">
        <div className="mx-auto flex max-w-6xl flex-col items-center justify-between gap-4 text-xs text-slate-500 md:flex-row">
          <Link href="/" className="text-base font-extrabold text-slate-900">
            🔵 SwapWise
          </Link>
          <p>© {new Date().getFullYear()} SwapWise. Research tool — not financial advice.</p>
          <div className="flex gap-5">
            <a href="/login">Sign in</a>
            <a href="/signup">Create account</a>
          </div>
        </div>
      </footer>
    </main>
  );
}

"use client";
import { useEffect, useRef, useState } from "react";
import Link from "next/link";
import { usePathname, useRouter } from "next/navigation";
import {
  Activity,
  Bell,
  ChevronDown,
  CircleHelp,
  LayoutDashboard,
  LogOut,
  Menu,
  Search,
  Settings,
  Star,
  UserRound,
  X,
} from "lucide-react";
import type { ReactNode } from "react";
import { useAuth } from "@/lib/auth";
const nav = [
  { href: "/overview", label: "Overview", icon: LayoutDashboard },
  { href: "/investigate", label: "Investigate", icon: Search },
  { href: "/watchlist", label: "Watchlist", icon: Star },
  { href: "/activity", label: "Activity", icon: Activity },
  { href: "/settings", label: "Settings", icon: Settings },
];
function userInitials(name: string | null, email: string | null, wallet: string | null): string {
  const src = name || email || wallet || "?";
  return src
    .split(/[\s@.…]+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((p) => p[0]!.toUpperCase())
    .join("");
}

function AccountMenu() {
  const [open, setOpen] = useState(false);
  const ref = useRef<HTMLDivElement>(null);
  const { user, walletSession, accessToken, signOut } = useAuth();
  const router = useRouter();

  useEffect(() => {
    if (!open) return;
    const onDoc = (e: MouseEvent) => {
      if (ref.current && !ref.current.contains(e.target as Node)) setOpen(false);
    };
    document.addEventListener("mousedown", onDoc);
    return () => document.removeEventListener("mousedown", onDoc);
  }, [open]);

  const name =
    (user?.user_metadata?.display_name as string | undefined) ??
    (user?.user_metadata?.full_name as string | undefined) ??
    user?.email ??
    (walletSession
      ? `Wallet ${walletSession.walletAddress.slice(0, 4)}…${walletSession.walletAddress.slice(-4)}`
      : null);
  const email = user?.email ?? null;
  const avatarUrl = user?.user_metadata?.avatar_url as string | undefined;
  const signedIn = Boolean(accessToken);

  async function onSignOut() {
    setOpen(false);
    await signOut();
    router.push("/");
  }

  return (
    <div className="relative" ref={ref}>
      <button
        className="flex items-center gap-2"
        onClick={() => setOpen((v) => !v)}
        aria-haspopup="menu"
        aria-expanded={open}
      >
        {avatarUrl ? (
          // eslint-disable-next-line @next/next/no-img-element
          <img src={avatarUrl} alt="" className="h-8 w-8 rounded-full object-cover" />
        ) : (
          <span className="grid h-8 w-8 place-items-center rounded-full bg-blue-100 text-[11px] font-semibold text-blue-700">
            {userInitials(name, email, walletSession?.walletAddress ?? null)}
          </span>
        )}
        <ChevronDown size={13} className={`text-slate-400 transition-transform ${open ? "rotate-180" : ""}`} />
      </button>
      {open && (
        <div className="absolute right-0 top-11 z-50 w-56 overflow-hidden rounded-xl border border-slate-100 bg-white py-1 shadow-xl">
          <div className="border-b border-slate-100 px-4 py-3">
            <b className="block truncate text-xs">{name ?? "Account"}</b>
            <span className="mt-0.5 block truncate text-[10px] text-slate-400">
              {email ?? (walletSession ? "Wallet session" : "Not signed in")}
            </span>
          </div>
          {signedIn ? (
            <>
              <Link
                href="/settings"
                onClick={() => setOpen(false)}
                className="flex items-center gap-2 px-4 py-2.5 text-xs text-slate-600 hover:bg-slate-50"
              >
                <UserRound size={14} /> Profile & Settings
              </Link>
              <button
                onClick={onSignOut}
                className="flex w-full items-center gap-2 px-4 py-2.5 text-left text-xs text-red-600 hover:bg-red-50"
              >
                <LogOut size={14} /> Sign out
              </button>
            </>
          ) : (
            <Link
              href="/login"
              onClick={() => setOpen(false)}
              className="flex items-center gap-2 px-4 py-2.5 text-xs text-blue-600 hover:bg-blue-50"
            >
              <UserRound size={14} /> Sign in
            </Link>
          )}
        </div>
      )}
    </div>
  );
}

export function Workspace({ children }: { children: ReactNode }) {
  const path = usePathname();
  const [open, setOpen] = useState(false);
  return (
    <div className="min-h-screen bg-[#f5f8ff]">
      <aside
        className={`fixed inset-y-0 left-0 z-50 w-[218px] border-r border-blue-100 bg-white px-4 py-5 transition-transform md:translate-x-0 ${open ? "translate-x-0" : "-translate-x-full"}`}
      >
        <div className="mb-9 flex items-center justify-between px-1">
          <Link href="/" className="flex items-center gap-2 text-lg font-bold">
            <span className="grid h-8 w-8 place-items-center rounded-full bg-blue-600 text-white">
              »
            </span>
            SwapWise
          </Link>
          <button onClick={() => setOpen(false)} className="md:hidden">
            <X size={18} />
          </button>
        </div>
        <div className="mb-3 px-2 text-[10px] font-semibold uppercase tracking-widest text-slate-400">
          Workspace
        </div>
        <nav className="space-y-1">
          {nav.map(({ href, label, icon: Icon }) => (
            <Link
              key={href}
              href={href}
              onClick={() => setOpen(false)}
              className={`sidebar-link ${path === href || path.startsWith(href + "/") ? "active" : ""}`}
            >
              <Icon size={16} />
              {label}
            </Link>
          ))}
        </nav>
        <div className="absolute bottom-6 left-5 right-5 rounded-xl bg-blue-50 p-3">
          <div className="flex items-center gap-2 text-[11px] font-semibold">
            <span className="h-2 w-2 rounded-full bg-emerald-500" />
            Solana Network
          </div>
          <p className="mt-1 text-[10px] text-slate-500">Network status is not connected</p>
        </div>
      </aside>
      <div className="min-h-screen md:pl-[218px]">
        <header className="sticky top-0 z-30 flex h-[66px] items-center gap-3 border-b border-blue-100 bg-white/90 px-4 backdrop-blur md:px-7">
          <button className="md:hidden" onClick={() => setOpen(true)}>
            <Menu size={19} />
          </button>
          <div className="flex max-w-[520px] flex-1 items-center gap-2 rounded-xl border border-slate-200 bg-slate-50 px-3 py-2">
            <Search size={15} className="text-slate-400" />
            <input
              className="w-full bg-transparent text-xs outline-none"
              placeholder="Search tokens or mint address..."
            />
            <kbd className="hidden rounded border bg-white px-1.5 py-0.5 text-[9px] text-slate-400 sm:block">
              ⌘ K
            </kbd>
          </div>
          <div className="ml-auto flex items-center gap-4">
            <button aria-label="Notifications" className="text-slate-500">
              <Bell size={17} />
            </button>
            <AccountMenu />
          </div>
        </header>
        <main className="mx-auto max-w-[1440px] p-4 md:p-7">{children}</main>
      </div>
      {open && (
        <button
          aria-label="Close menu"
          className="fixed inset-0 z-40 bg-slate-900/20 md:hidden"
          onClick={() => setOpen(false)}
        />
      )}
    </div>
  );
}
export function PageHeading({
  title,
  description,
  action,
}: {
  title: string;
  description: string;
  action?: ReactNode;
}) {
  return (
    <div className="mb-6 flex flex-wrap items-start justify-between gap-4">
      <div>
        <h1 className="text-xl font-bold tracking-tight md:text-2xl">{title}</h1>
        <p className="mt-1 text-xs text-slate-500">{description}</p>
      </div>
      {action}
    </div>
  );
}
export function MiniChart() {
  return (
    <div className="chart-grid relative h-40 overflow-hidden rounded-xl bg-gradient-to-b from-blue-50/70 to-white p-2">
      <svg viewBox="0 0 600 150" preserveAspectRatio="none" className="h-full w-full">
        <defs>
          <linearGradient id="area" x1="0" x2="0" y1="0" y2="1">
            <stop offset="0" stopColor="#3b82f6" stopOpacity=".22" />
            <stop offset="1" stopColor="#3b82f6" stopOpacity="0" />
          </linearGradient>
        </defs>
        <path
          d="M0 120 C25 110 35 90 55 100 S90 80 110 87 S140 48 165 68 S195 60 220 78 S260 45 280 60 S315 28 340 48 S380 66 400 50 S430 80 455 65 S490 90 510 66 S550 52 570 44 L600 30 L600 150 L0 150Z"
          fill="url(#area)"
        />
        <path
          d="M0 120 C25 110 35 90 55 100 S90 80 110 87 S140 48 165 68 S195 60 220 78 S260 45 280 60 S315 28 340 48 S380 66 400 50 S430 80 455 65 S490 90 510 66 S550 52 570 44 L600 30"
          fill="none"
          stroke="#3478ff"
          strokeWidth="2.5"
        />
      </svg>
    </div>
  );
}
export function Placeholder({ title, description }: { title: string; description: string }) {
  return (
    <div className="panel flex min-h-[260px] flex-col items-center justify-center p-8 text-center">
      <div className="mb-3 grid h-12 w-12 place-items-center rounded-2xl bg-blue-50 text-blue-600">
        <CircleHelp size={22} />
      </div>
      <h3 className="text-sm font-semibold">{title}</h3>
      <p className="mt-2 max-w-md text-xs leading-5 text-slate-500">{description}</p>
    </div>
  );
}

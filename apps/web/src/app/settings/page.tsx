"use client";
import { useState } from "react";
import { useRouter } from "next/navigation";
import {
  Bell,
  LockKeyhole,
  UserRound,
  Wallet,
  ShieldCheck,
  ChevronRight,
  LogOut,
  type LucideIcon,
} from "lucide-react";
import { Workspace, PageHeading } from "@/components/workspace";
import { Card, Button } from "@/components/ui";
import { useAuth } from "@/lib/auth";

function initials(name: string | null, email: string | null): string {
  const src = name || email || "?";
  return src
    .split(/[\s@.]+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((p) => p[0]!.toUpperCase())
    .join("");
}

export default function Settings() {
  const [tab, setTab] = useState("Profile");
  const [alerts, setAlerts] = useState(true);
  const tabs = ["Profile", "Preferences", "Security", "Notifications"];
  const { user, walletSession, accessToken, signOut } = useAuth();
  const router = useRouter();

  const displayName =
    (user?.user_metadata?.display_name as string | undefined) ??
    (user?.user_metadata?.full_name as string | undefined) ??
    user?.email ??
    (walletSession ? `Wallet ${walletSession.walletAddress.slice(0, 4)}…${walletSession.walletAddress.slice(-4)}` : null);
  const email = user?.email ?? null;
  const avatarUrl = user?.user_metadata?.avatar_url as string | undefined;
  const walletAddr = walletSession?.walletAddress ?? null;

  async function onSignOut() {
    await signOut();
    router.push("/");
  }

  const signedIn = Boolean(accessToken);

  return (
    <Workspace>
      <PageHeading title="Profile & Settings" description="Manage your account and preferences." />
      <div className="mb-5 flex flex-wrap gap-5 border-b border-blue-100">
        {tabs.map((t) => (
          <button
            key={t}
            onClick={() => setTab(t)}
            className={`pb-3 text-xs font-medium ${tab === t ? "border-b-2 border-blue-600 text-blue-600" : "text-slate-400"}`}
          >
            {t}
          </button>
        ))}
      </div>
      <div className="grid gap-4 lg:grid-cols-[260px_1fr]">
        <Card className="flex flex-col items-center p-6 text-center">
          {avatarUrl ? (
            // eslint-disable-next-line @next/next/no-img-element
            <img src={avatarUrl} alt="" className="h-20 w-20 rounded-full object-cover" />
          ) : (
            <div className="grid h-20 w-20 place-items-center rounded-full bg-blue-100 text-2xl font-semibold text-blue-700">
              {initials(displayName, email)}
            </div>
          )}
          <b className="mt-3 text-sm">{displayName ?? "Not signed in"}</b>
          <span className="mt-1 text-xs text-slate-400">
            {email ?? (walletSession ? "Wallet session" : "—")}
          </span>
          {signedIn && (
            <Button variant="outline" className="mt-4 !py-2" onClick={onSignOut}>
              <LogOut size={13} /> Sign out
            </Button>
          )}
        </Card>
        <Card className="p-5">
          <h2 className="text-sm font-semibold">{tab} Settings</h2>
          {!signedIn && (
            <p className="mt-3 rounded-lg border border-amber-200 bg-amber-50 px-3 py-2 text-xs text-amber-800">
              You are not signed in —{" "}
              <a className="font-semibold underline" href="/login">
                sign in
              </a>{" "}
              to manage your account.
            </p>
          )}
          <div className="mt-4 divide-y divide-slate-100">
            {(
              (tab === "Profile"
                ? [
                    ["Email Address", email ?? "Not available", UserRound],
                    [
                      "Sign-in method",
                      walletSession && !user ? "Solana wallet" : user?.app_metadata?.provider ?? "Email",
                      ShieldCheck,
                    ],
                    ["Connected Wallet", walletAddr ? `${walletAddr.slice(0, 6)}…${walletAddr.slice(-4)}` : "No wallet connected", Wallet],
                  ]
                : tab === "Security"
                  ? [
                      ["Session type", walletSession ? "Wallet session (24h)" : "Supabase session", LockKeyhole],
                      ["Connected Wallet", walletAddr ? `${walletAddr.slice(0, 6)}…${walletAddr.slice(-4)}` : "No wallet connected", Wallet],
                    ]
                  : tab === "Notifications"
                    ? [["Email notifications", alerts ? "Enabled" : "Disabled", Bell]]
                    : [
                        ["Default network", "Solana", Wallet],
                        ["Display preferences", "Light theme", UserRound],
                      ]) as unknown as readonly [string, string, LucideIcon][]
            ).map(([label, value, Icon]: readonly [string, string, LucideIcon]) => (
              <div key={label} className="flex items-center gap-3 py-4">
                <Icon size={17} className="text-blue-600" />
                <div className="flex-1">
                  <b className="block text-xs">{label}</b>
                  <span className="mt-1 block text-[10px] text-slate-400">{value}</span>
                </div>
                {tab === "Notifications" ? (
                  <button
                    onClick={() => setAlerts(!alerts)}
                    className={`h-6 w-11 rounded-full p-1 ${alerts ? "bg-blue-600" : "bg-slate-300"}`}
                  >
                    <span
                      className={`block h-4 w-4 rounded-full bg-white transition-transform ${alerts ? "translate-x-5" : ""}`}
                    />
                  </button>
                ) : (
                  <ChevronRight size={15} className="text-slate-400" />
                )}
              </div>
            ))}
          </div>
        </Card>
      </div>
    </Workspace>
  );
}

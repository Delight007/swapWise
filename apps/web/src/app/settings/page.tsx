"use client";
import { useState } from "react";
import {
  Bell,
  LockKeyhole,
  UserRound,
  Wallet,
  ShieldCheck,
  ChevronRight,
  type LucideIcon,
} from "lucide-react";
import { Workspace, PageHeading } from "@/components/workspace";
import { Card } from "@/components/ui";
export default function Settings() {
  const [tab, setTab] = useState("Profile");
  const [alerts, setAlerts] = useState(true);
  const tabs = ["Profile", "Preferences", "Security", "Notifications"];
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
          <div className="grid h-20 w-20 place-items-center rounded-full bg-blue-100 text-2xl font-semibold text-blue-700">
            JD
          </div>
          <b className="mt-3 text-sm">John Doe</b>
          <span className="mt-1 text-xs text-slate-400">john@example.com</span>
          <button className="btn btn-outline mt-4 !py-2">Change Avatar</button>
        </Card>
        <Card className="p-5">
          <h2 className="text-sm font-semibold">{tab} Settings</h2>
          <div className="mt-4 divide-y divide-slate-100">
            {(
              (tab === "Profile"
                ? [
                    ["Email Address", "john@example.com", UserRound],
                    ["Password", "Manage password", LockKeyhole],
                    ["Connected Wallets", "No wallet connected", Wallet],
                  ]
                : tab === "Security"
                  ? [
                      ["Two-Factor Authentication", "Not configured", ShieldCheck],
                      ["Connected Wallets", "No wallet connected", Wallet],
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
          <p className="mt-3 text-[10px] text-slate-400">
            Settings are a frontend preview. Account services are not connected.
          </p>
        </Card>
      </div>
    </Workspace>
  );
}

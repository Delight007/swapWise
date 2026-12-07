"use client";

import Link from "next/link";
import { Bell, Menu } from "lucide-react";

import { useUiStore } from "@/lib/store";
import { SearchInput } from "@/components/ui/search-input";
import { Tooltip } from "@/components/ui/overlay";

export function Topbar() {
  const { setMobileNavOpen } = useUiStore();

  return (
    <header className="sticky top-0 z-30 flex h-16 items-center gap-3 border-b border-sw-border bg-sw-surface/90 px-4 backdrop-blur md:px-6">
      <button
        className="rounded-sw-sm p-2 text-sw-muted hover:bg-sw-surface-soft lg:hidden"
        onClick={() => setMobileNavOpen(true)}
        aria-label="Open navigation"
      >
        <Menu className="h-5 w-5" />
      </button>

      <div className="w-full max-w-md">
        <SearchInput aria-label="Global token search" placeholder="Search token, symbol or mint…" />
      </div>

      <div className="ml-auto flex items-center gap-1">
        <Tooltip content="Notifications">
          <button
            className="relative rounded-sw-md p-2 text-sw-muted hover:bg-sw-surface-soft hover:text-sw-ink"
            aria-label="Notifications"
          >
            <Bell className="h-5 w-5" />
            <span
              className="absolute right-1.5 top-1.5 h-2 w-2 rounded-full bg-sw-primary"
              aria-hidden
            />
          </button>
        </Tooltip>

        <Link
          href="/settings"
          className="ml-1 flex items-center gap-2 rounded-sw-md px-2 py-1.5 hover:bg-sw-surface-soft"
          aria-label="Profile and settings"
        >
          <span className="flex h-8 w-8 items-center justify-center rounded-full bg-sw-primary-soft text-sm font-semibold text-sw-primary">
            ·
          </span>
          <span className="hidden text-sm font-medium text-sw-ink sm:block">Account</span>
        </Link>
      </div>
    </header>
  );
}

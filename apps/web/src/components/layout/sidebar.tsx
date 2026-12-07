"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";
import {
  Activity,
  ChevronsLeft,
  ChevronsRight,
  Compass,
  LayoutDashboard,
  Settings,
  Star,
} from "lucide-react";

import { cn } from "@/lib/utils";
import { useUiStore } from "@/lib/store";
import { Tooltip } from "@/components/ui/overlay";

const NAV_ITEMS = [
  { href: "/overview", label: "Overview", icon: LayoutDashboard },
  { href: "/investigate", label: "Investigate", icon: Compass },
  { href: "/watchlist", label: "Watchlist", icon: Star },
  { href: "/activity", label: "Activity", icon: Activity },
  { href: "/settings", label: "Settings", icon: Settings },
];

export function Logo({ collapsed }: { collapsed?: boolean }) {
  return (
    <Link href="/" className="flex items-center gap-2 px-1">
      <span className="flex h-8 w-8 items-center justify-center rounded-sw-md bg-sw-primary text-white">
        <Compass className="h-4.5 w-4.5" aria-hidden />
      </span>
      {!collapsed && <span className="text-lg font-bold tracking-tight text-sw-ink">SwapWise</span>}
    </Link>
  );
}

export function SidebarNav({ mobile = false }: { mobile?: boolean }) {
  const pathname = usePathname();
  const { sidebarCollapsed, toggleSidebar, setMobileNavOpen } = useUiStore();
  const collapsed = !mobile && sidebarCollapsed;

  return (
    <div className="flex h-full flex-col">
      <div className="flex h-16 items-center justify-between border-b border-sw-border px-4">
        <Logo collapsed={collapsed} />
        {!mobile && (
          <button
            onClick={toggleSidebar}
            aria-label={collapsed ? "Expand sidebar" : "Collapse sidebar"}
            className="rounded-sw-sm p-1.5 text-sw-muted hover:bg-sw-surface-soft hover:text-sw-ink"
          >
            {collapsed ? (
              <ChevronsRight className="h-4 w-4" />
            ) : (
              <ChevronsLeft className="h-4 w-4" />
            )}
          </button>
        )}
      </div>

      <nav className="flex-1 space-y-1 overflow-y-auto p-3" aria-label="Main">
        {NAV_ITEMS.map(({ href, label, icon: Icon }) => {
          const active = pathname === href || pathname.startsWith(href + "/");
          const link = (
            <Link
              key={href}
              href={href}
              onClick={() => mobile && setMobileNavOpen(false)}
              aria-current={active ? "page" : undefined}
              className={cn(
                "flex items-center gap-3 rounded-sw-md px-3 py-2.5 text-sm font-medium transition-colors",
                collapsed && "justify-center px-2",
                active
                  ? "bg-sw-primary-soft text-sw-primary"
                  : "text-sw-muted hover:bg-sw-surface-soft hover:text-sw-ink",
              )}
            >
              <Icon className="h-5 w-5 shrink-0" aria-hidden />
              {!collapsed && <span>{label}</span>}
            </Link>
          );
          return collapsed ? (
            <Tooltip key={href} content={label} side="right">
              {link}
            </Tooltip>
          ) : (
            link
          );
        })}
      </nav>

      {!mobile && !collapsed && (
        <div className="border-t border-sw-border p-3">
          <p className="px-3 text-xs text-sw-faint">Understand before you swap.</p>
        </div>
      )}
    </div>
  );
}

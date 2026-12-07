"use client";

import { useUiStore } from "@/lib/store";
import { SidebarNav } from "./sidebar";
import { Topbar } from "./topbar";
import { cn } from "@/lib/utils";

export function AppShell({ children }: { children: React.ReactNode }) {
  const { sidebarCollapsed, mobileNavOpen, setMobileNavOpen } = useUiStore();

  return (
    <div className="flex min-h-screen bg-sw-bg">
      {/* Desktop sidebar */}
      <aside
        className={cn(
          "fixed inset-y-0 left-0 z-40 hidden border-r border-sw-border bg-sw-surface transition-[width] duration-200 lg:block",
          sidebarCollapsed ? "w-[4.5rem]" : "w-64",
        )}
      >
        <SidebarNav />
      </aside>

      {/* Mobile drawer */}
      {mobileNavOpen && (
        <div className="fixed inset-0 z-50 lg:hidden">
          <div
            className="absolute inset-0 bg-sw-ink/40"
            onClick={() => setMobileNavOpen(false)}
            aria-hidden
          />
          <aside className="absolute inset-y-0 left-0 w-72 border-r border-sw-border bg-sw-surface shadow-sw-lg">
            <SidebarNav mobile />
          </aside>
        </div>
      )}

      <div
        className={cn(
          "flex min-w-0 flex-1 flex-col transition-[margin] duration-200",
          sidebarCollapsed ? "lg:ml-[4.5rem]" : "lg:ml-64",
        )}
      >
        <Topbar />
        <main className="mx-auto w-full max-w-[72rem] flex-1 px-4 py-6 md:px-6 md:py-8">
          {children}
        </main>
      </div>
    </div>
  );
}

import Link from "next/link";
import { ChevronRight } from "lucide-react";

import { cn } from "@/lib/utils";

export function PageHeader({
  title,
  description,
  actions,
  breadcrumbs,
  className,
}: {
  title: string;
  description?: string | undefined;
  actions?: React.ReactNode;
  breadcrumbs?: { label: string; href?: string }[];
  className?: string | undefined;
}) {
  return (
    <div className={cn("mb-6", className)}>
      {breadcrumbs && breadcrumbs.length > 0 && (
        <nav aria-label="Breadcrumb" className="mb-2 flex items-center gap-1 text-xs text-sw-muted">
          {breadcrumbs.map((crumb, i) => (
            <span key={crumb.label} className="flex items-center gap-1">
              {i > 0 && <ChevronRight className="h-3 w-3" aria-hidden />}
              {crumb.href ? (
                <Link href={crumb.href} className="hover:text-sw-primary">
                  {crumb.label}
                </Link>
              ) : (
                <span className="text-sw-ink">{crumb.label}</span>
              )}
            </span>
          ))}
        </nav>
      )}
      <div className="flex flex-wrap items-start justify-between gap-4">
        <div>
          <h1 className="text-2xl font-bold tracking-tight text-sw-ink">{title}</h1>
          {description && <p className="mt-1 text-sm text-sw-muted">{description}</p>}
        </div>
        {actions && <div className="flex items-center gap-2">{actions}</div>}
      </div>
    </div>
  );
}

/** Shows data freshness honestly — never hides staleness (docs/08). */
export function FreshnessIndicator({
  fetchedAt,
  isStale = false,
}: {
  fetchedAt?: string | Date | null;
  isStale?: boolean;
}) {
  if (!fetchedAt) return null;
  const date = fetchedAt instanceof Date ? fetchedAt : new Date(fetchedAt);
  const invalid = Number.isNaN(date.getTime());
  const label = invalid
    ? "Unknown"
    : date.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
  return (
    <span
      className={cn(
        "inline-flex items-center gap-1.5 text-xs",
        isStale ? "text-sw-warning" : "text-sw-muted",
      )}
      title={invalid ? undefined : date.toLocaleString()}
    >
      <span
        className={cn("h-1.5 w-1.5 rounded-full", isStale ? "bg-sw-warning" : "bg-sw-success")}
        aria-hidden
      />
      {isStale ? `Stale · ${label}` : `Updated ${label}`}
    </span>
  );
}

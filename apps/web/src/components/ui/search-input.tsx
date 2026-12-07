import { Search } from "lucide-react";

import { cn } from "@/lib/utils";

export function SearchInput({
  className,
  placeholder = "Search token name, symbol or mint address…",
  ...props
}: React.InputHTMLAttributes<HTMLInputElement>) {
  return (
    <div className={cn("relative", className)}>
      <Search
        className="pointer-events-none absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-sw-faint"
        aria-hidden
      />
      <input
        type="search"
        placeholder={placeholder}
        className={cn(
          "h-10 w-full rounded-sw-md border border-sw-border bg-sw-surface pl-9 pr-3 text-sm",
          "text-sw-ink placeholder:text-sw-faint transition-colors",
          "focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-sw-primary",
        )}
        {...props}
      />
    </div>
  );
}

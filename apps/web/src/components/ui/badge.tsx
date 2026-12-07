import { cn } from "@/lib/utils";

type Tone = "neutral" | "primary" | "success" | "warning" | "danger" | "info";

const tones: Record<Tone, string> = {
  neutral: "bg-sw-surface-soft text-sw-muted border-sw-border",
  primary: "bg-sw-primary-soft text-sw-primary border-transparent",
  success: "bg-sw-success-soft text-sw-success border-transparent",
  warning: "bg-sw-warning-soft text-sw-warning border-transparent",
  danger: "bg-sw-danger-soft text-sw-danger border-transparent",
  info: "bg-sw-info-soft text-sw-info border-transparent",
};

export function Badge({
  tone = "neutral",
  className,
  children,
}: {
  tone?: Tone | undefined;
  className?: string | undefined;
  children: React.ReactNode;
}) {
  return (
    <span
      className={cn(
        "inline-flex items-center gap-1 rounded-full border px-2.5 py-0.5 text-xs font-medium",
        tones[tone],
        className,
      )}
    >
      {children}
    </span>
  );
}

export type DataQuality =
  "verified" | "calculated" | "estimated" | "unavailable" | "stale" | "conflicting";

const qualityTone: Record<DataQuality, Tone> = {
  verified: "success",
  calculated: "info",
  estimated: "warning",
  unavailable: "neutral",
  stale: "warning",
  conflicting: "danger",
};

const qualityLabel: Record<DataQuality, string> = {
  verified: "Verified",
  calculated: "Calculated",
  estimated: "Estimated",
  unavailable: "Unavailable",
  stale: "Stale",
  conflicting: "Conflicting",
};

/** Data provenance badge — never implies safety, only data quality (docs/08). */
export function QualityBadge({ quality, className }: { quality: DataQuality; className?: string }) {
  return (
    <Badge tone={qualityTone[quality]} className={className}>
      {qualityLabel[quality]}
    </Badge>
  );
}

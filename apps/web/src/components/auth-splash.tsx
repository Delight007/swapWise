"use client";

/// Full-screen branded splash shown during auth transitions
/// (sign-in, sign-up, OAuth callback, wallet verification).
export function AuthSplash({ label = "Signing you in…" }: { label?: string }) {
  return (
    <div className="fixed inset-0 z-[100] grid place-items-center bg-white">
      <div className="flex flex-col items-center">
        <div className="relative grid h-20 w-20 place-items-center">
          <span className="splash-ring absolute inset-0 rounded-3xl border-2 border-blue-200" />
          <span
            className="splash-ring absolute inset-0 rounded-3xl border-2 border-blue-300"
            style={{ animationDelay: "0.6s" }}
          />
          {/* eslint-disable-next-line @next/next/no-img-element */}
          <img
            src="/swapwise-mark.svg"
            alt="SwapWise"
            className="splash-logo relative h-16 w-16 rounded-2xl"
          />
        </div>
        <p className="splash-text mt-6 text-sm font-semibold text-slate-700">{label}</p>
        <p className="splash-text mt-1 text-[11px] text-slate-400" style={{ animationDelay: "0.15s" }}>
          SwapWise
        </p>
      </div>
    </div>
  );
}

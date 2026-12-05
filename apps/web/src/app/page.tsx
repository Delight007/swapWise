export default function HomePage() {
  return (
    <main className="flex min-h-screen items-center justify-center px-4">
      <div className="w-full max-w-xl rounded-2xl border border-sw-border bg-sw-surface p-6 shadow-sm sm:p-8">
        <p className="text-sm font-medium text-sw-muted">SwapWise</p>
        <h1 className="mt-2 text-2xl font-semibold tracking-tight text-sw-deep">
          Understand before you swap.
        </h1>
        <p className="mt-3 text-sm leading-6 text-sw-text-muted">
          Solana token investigation and transaction intelligence. Foundation
          scaffold — Phase 1.1.
        </p>
        <div className="mt-6 flex flex-wrap gap-2">
          <span className="rounded-full bg-sw-success-bg px-3 py-1 text-xs font-medium text-sw-success">
            Tailwind v4 tokens active
          </span>
          <span className="rounded-full bg-sw-info-bg px-3 py-1 text-xs font-medium text-sw-info">
            Next.js App Router
          </span>
        </div>
      </div>
    </main>
  );
}

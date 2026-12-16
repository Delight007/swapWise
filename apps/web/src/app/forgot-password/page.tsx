"use client";
import { useState } from "react";
import Link from "next/link";
import { Mail, ArrowRight } from "lucide-react";
import { getSupabase } from "@/lib/supabase";

export default function ForgotPassword() {
  const [email, setEmail] = useState("");
  const [sent, setSent] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  async function onSubmit(e: React.FormEvent) {
    e.preventDefault();
    const sb = getSupabase();
    if (!sb) {
      setError("Auth is not configured.");
      return;
    }
    setBusy(true);
    setError(null);
    const { error } = await sb.auth.resetPasswordForEmail(email, {
      redirectTo: `${window.location.origin}/reset-password`,
    });
    setBusy(false);
    if (error) setError(error.message);
    else setSent(true);
  }

  return (
    <main className="grid min-h-screen place-items-center bg-white px-6">
      <div className="w-full max-w-[390px]">
        <Link href="/" className="mb-10 flex items-center gap-2 text-lg font-bold">
          <span className="grid h-8 w-8 place-items-center rounded-full bg-blue-600 text-white">
            »
          </span>
          SwapWise
        </Link>
        <h1 className="text-2xl font-bold">Reset password</h1>
        <p className="mt-2 text-sm text-slate-500">Enter your email and we’ll send a reset link.</p>
        {sent ? (
          <p className="mt-6 rounded-lg border border-emerald-200 bg-emerald-50 px-3 py-2 text-xs text-emerald-700">
            Reset link sent — check your inbox.
          </p>
        ) : (
          <form className="mt-6 space-y-4" onSubmit={onSubmit}>
            {error && (
              <p className="rounded-lg border border-red-200 bg-red-50 px-3 py-2 text-xs text-red-700">
                {error}
              </p>
            )}
            <label className="block text-xs font-semibold">
              Email Address
              <div className="relative mt-2">
                <Mail className="absolute left-3 top-1/2 -translate-y-1/2 text-slate-400" size={15} />
                <input
                  required
                  type="email"
                  className="field pl-9"
                  value={email}
                  onChange={(e) => setEmail(e.target.value)}
                />
              </div>
            </label>
            <button className="btn btn-primary w-full" disabled={busy}>
              {busy ? "Sending…" : "Send reset link"} <ArrowRight size={14} />
            </button>
          </form>
        )}
        <p className="mt-6 text-center text-xs text-slate-500">
          <Link className="font-semibold text-blue-600" href="/login">
            Back to sign in
          </Link>
        </p>
      </div>
    </main>
  );
}

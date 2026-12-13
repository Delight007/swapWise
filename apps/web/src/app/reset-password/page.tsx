"use client";
import { useState } from "react";
import Link from "next/link";
import { useRouter } from "next/navigation";
import { LockKeyhole, ArrowRight } from "lucide-react";
import { getSupabase } from "@/lib/supabase";

export default function ResetPassword() {
  const [password, setPassword] = useState("");
  const [confirm, setConfirm] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [done, setDone] = useState(false);
  const [busy, setBusy] = useState(false);
  const router = useRouter();

  async function onSubmit(e: React.FormEvent) {
    e.preventDefault();
    if (password !== confirm) {
      setError("Passwords do not match.");
      return;
    }
    const sb = getSupabase();
    if (!sb) {
      setError("Auth is not configured.");
      return;
    }
    setBusy(true);
    setError(null);
    const { error } = await sb.auth.updateUser({ password });
    setBusy(false);
    if (error) setError(error.message);
    else {
      setDone(true);
      setTimeout(() => router.push("/overview"), 1200);
    }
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
        <h1 className="text-2xl font-bold">Choose a new password</h1>
        {done ? (
          <p className="mt-6 rounded-lg border border-emerald-200 bg-emerald-50 px-3 py-2 text-xs text-emerald-700">
            Password updated — redirecting…
          </p>
        ) : (
          <form className="mt-6 space-y-4" onSubmit={onSubmit}>
            {error && (
              <p className="rounded-lg border border-red-200 bg-red-50 px-3 py-2 text-xs text-red-700">
                {error}
              </p>
            )}
            <label className="block text-xs font-semibold">
              New password
              <div className="relative mt-2">
                <LockKeyhole className="absolute left-3 top-3 text-slate-400" size={15} />
                <input
                  required
                  minLength={8}
                  type="password"
                  className="field pl-9"
                  value={password}
                  onChange={(e) => setPassword(e.target.value)}
                />
              </div>
            </label>
            <label className="block text-xs font-semibold">
              Confirm password
              <input
                required
                minLength={8}
                type="password"
                className="field mt-1.5"
                value={confirm}
                onChange={(e) => setConfirm(e.target.value)}
              />
            </label>
            <button className="btn btn-primary w-full" disabled={busy}>
              {busy ? "Updating…" : "Update password"} <ArrowRight size={14} />
            </button>
          </form>
        )}
      </div>
    </main>
  );
}

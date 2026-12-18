"use client";
import { useState } from "react";
import Link from "next/link";
import { useRouter } from "next/navigation";
import { ArrowRight, Eye, EyeOff, Mail, LockKeyhole, UserRound, Layers, Wallet } from "lucide-react";
import { useAuth } from "@/lib/auth";
import { walletSignIn, walletAvailable } from "@/lib/wallet";
import { AuthSplash } from "@/components/auth-splash";

function GoogleIcon() {
  return (
    <svg width="15" height="15" viewBox="0 0 24 24" aria-hidden="true">
      <path
        fill="#4285F4"
        d="M23.5 12.27c0-.85-.08-1.66-.22-2.45H12v4.64h6.45a5.52 5.52 0 0 1-2.39 3.62v3h3.87c2.26-2.09 3.57-5.17 3.57-8.81Z"
      />
      <path
        fill="#34A853"
        d="M12 24c3.24 0 5.96-1.07 7.94-2.91l-3.87-3c-1.07.72-2.44 1.15-4.07 1.15-3.13 0-5.78-2.11-6.73-4.96H1.29v3.1A12 12 0 0 0 12 24Z"
      />
      <path
        fill="#FBBC05"
        d="M5.27 14.28a7.2 7.2 0 0 1 0-4.56v-3.1H1.29a12 12 0 0 0 0 10.76l3.98-3.1Z"
      />
      <path
        fill="#EA4335"
        d="M12 4.77c1.76 0 3.34.6 4.58 1.8l3.44-3.44A11.97 11.97 0 0 0 12 0 12 12 0 0 0 1.29 6.62l3.98 3.1C6.22 6.88 8.87 4.77 12 4.77Z"
      />
    </svg>
  );
}

export default function Signup() {
  const [show, setShow] = useState(false);
  const [name, setName] = useState("");
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [confirm, setConfirm] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [redirecting, setRedirecting] = useState(false);
  const { signUp, signInWithGoogle, setWalletSession, configured } = useAuth();
  const router = useRouter();

  function goOverview() {
    setRedirecting(true);
    setTimeout(() => router.push("/overview"), 1100);
  }

  async function onSubmit(e: React.FormEvent) {
    e.preventDefault();
    setError(null);
    if (password !== confirm) {
      setError("Passwords do not match.");
      return;
    }
    setBusy(true);
    const { error } = await signUp(email, password, name || undefined);
    setBusy(false);
    if (error) setError(error);
    else {
      setNotice("Account created. Check your email to verify, then sign in.");
      setTimeout(() => router.push("/login"), 1500);
    }
  }

  async function onGoogle() {
    setError(null);
    const { error } = await signInWithGoogle();
    if (error) setError(error);
  }

  async function onWallet() {
    setBusy(true);
    setError(null);
    try {
      const s = await walletSignIn();
      setWalletSession(s);
      goOverview();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Wallet sign-in failed.");
    } finally {
      setBusy(false);
    }
  }

  if (redirecting) return <AuthSplash />;

  return (
    <main className="grid min-h-screen bg-white md:grid-cols-2">
      <section className="flex items-center justify-center px-6 py-10">
        <div className="w-full max-w-[390px]">
          <Link href="/" className="mb-10 flex items-center gap-2 text-lg font-bold">
            <img src="/swapwise-mark.svg" alt="SwapWise" className="h-8 w-8 rounded-2xl" />
            SwapWise
          </Link>
          <h1 className="text-3xl font-bold">Create Account</h1>
          <p className="mt-2 text-sm text-slate-500">
            Join SwapWise and start your Solana research journey.
          </p>
          {!configured && (
            <p className="mt-4 rounded-lg border border-amber-200 bg-amber-50 px-3 py-2 text-xs text-amber-800">
              Auth backend is not configured — set NEXT_PUBLIC_SUPABASE_URL and
              NEXT_PUBLIC_SUPABASE_ANON_KEY to enable sign-up.
            </p>
          )}
          {error && (
            <p className="mt-4 rounded-lg border border-red-200 bg-red-50 px-3 py-2 text-xs text-red-700">
              {error}
            </p>
          )}
          {notice && (
            <p className="mt-4 rounded-lg border border-emerald-200 bg-emerald-50 px-3 py-2 text-xs text-emerald-700">
              {notice}
            </p>
          )}
          <form className="mt-6 space-y-3" onSubmit={onSubmit}>
            <label className="block text-xs font-semibold">
              Full Name
              <div className="relative mt-1.5">
                <UserRound className="absolute left-3 top-1/2 -translate-y-1/2 text-slate-400" size={15} />
                <input
                  placeholder="Your name"
                  className="field pl-9"
                  value={name}
                  onChange={(e) => setName(e.target.value)}
                />
              </div>
            </label>
            <label className="block text-xs font-semibold">
              Email Address
              <div className="relative mt-1.5">
                <Mail className="absolute left-3 top-1/2 -translate-y-1/2 text-slate-400" size={15} />
                <input
                  required
                  type="email"
                  placeholder="you@example.com"
                  className="field pl-9"
                  value={email}
                  onChange={(e) => setEmail(e.target.value)}
                />
              </div>
            </label>
            <label className="block text-xs font-semibold">
              Password
              <div className="relative mt-1.5">
                <LockKeyhole className="absolute left-3 top-1/2 -translate-y-1/2 text-slate-400" size={15} />
                <input
                  required
                  minLength={8}
                  type={show ? "text" : "password"}
                  placeholder="Create a password"
                  className="field pl-9 pr-10"
                  value={password}
                  onChange={(e) => setPassword(e.target.value)}
                />
                <button
                  type="button"
                  onClick={() => setShow(!show)}
                  className="absolute right-3 top-1/2 -translate-y-1/2 text-slate-400"
                >
                  {show ? <EyeOff size={15} /> : <Eye size={15} />}
                </button>
              </div>
            </label>
            <label className="block text-xs font-semibold">
              Confirm Password
              <input
                required
                minLength={8}
                type="password"
                placeholder="Confirm your password"
                className="field mt-1.5"
                value={confirm}
                onChange={(e) => setConfirm(e.target.value)}
              />
            </label>
            <button className="btn btn-primary mt-2 w-full" disabled={busy}>
              {busy ? "Creating…" : "Create Account"} <ArrowRight size={14} />
            </button>
          </form>
          <div className="my-4 flex items-center gap-3 text-[10px] text-slate-400">
            <span className="h-px flex-1 bg-slate-200" />
            Or sign up with
            <span className="h-px flex-1 bg-slate-200" />
          </div>
          <div className="grid grid-cols-2 gap-3">
            <button className="btn btn-outline flex items-center justify-center gap-2" onClick={onGoogle} disabled={!configured}>
              <GoogleIcon /> Google
            </button>
            <button
              className="btn btn-outline flex items-center justify-center gap-2"
              onClick={onWallet}
              disabled={busy || !walletAvailable()}
            >
              <Wallet size={15} /> Wallet
            </button>
          </div>
          <p className="mt-6 text-center text-xs text-slate-500">
            Already have an account?{" "}
            <Link className="font-semibold text-blue-600" href="/login">
              Sign in
            </Link>
          </p>
        </div>
      </section>
      <aside className="relative hidden items-center overflow-hidden bg-gradient-to-br from-blue-50 via-[#eaf2ff] to-white p-12 md:flex">
        <div className="absolute right-10 top-10 h-80 w-80 rounded-full bg-blue-200/60 blur-3xl" />
        <div className="relative mx-auto max-w-sm">
          <div className="mb-12 grid h-48 place-items-center">
            <div className="relative grid h-36 w-36 place-items-center rounded-[32px] border border-blue-200 bg-white/80 shadow-2xl shadow-blue-200/70">
              <Layers size={70} className="text-blue-600" />
              <span className="absolute -right-8 -top-5 h-12 w-12 rounded-xl bg-blue-300/70" />
              <span className="absolute -bottom-5 -left-8 h-14 w-14 rounded-xl bg-indigo-200/80" />
            </div>
          </div>
          <h2 className="text-3xl font-bold">
            Build Your
            <br />
            Research Portfolio
          </h2>
          <p className="mt-4 text-sm leading-6 text-slate-600">
            Track tokens, save insights, and stay informed.
          </p>
        </div>
      </aside>
    </main>
  );
}

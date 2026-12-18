"use client";
import { useState } from "react";
import Link from "next/link";
import { useRouter } from "next/navigation";
import { ArrowRight, Eye, EyeOff, LockKeyhole, Mail, ShieldCheck, BarChart3, Wallet } from "lucide-react";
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

export default function Login() {
  const [show, setShow] = useState(false);
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [redirecting, setRedirecting] = useState(false);
  const { signIn, signInWithGoogle, setWalletSession, configured } = useAuth();
  const router = useRouter();

  function goOverview() {
    setRedirecting(true);
    setTimeout(() => router.push("/overview"), 1100);
  }

  async function onSubmit(e: React.FormEvent) {
    e.preventDefault();
    setBusy(true);
    setError(null);
    const { error } = await signIn(email, password);
    setBusy(false);
    if (error) setError(error);
    else goOverview();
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
          <Link href="/" className="mb-12 flex items-center gap-2 text-lg font-bold">
            <img src="/swapwise-mark.svg" alt="SwapWise" className="h-8 w-8 rounded-2xl" />
            SwapWise
          </Link>
          <h1 className="text-3xl font-bold">Welcome Back</h1>
          <p className="mt-2 text-sm leading-6 text-slate-500">
            Sign in to your account to continue with SwapWise.
          </p>
          {!configured && (
            <p className="mt-4 rounded-lg border border-amber-200 bg-amber-50 px-3 py-2 text-xs text-amber-800">
              Auth backend is not configured — set NEXT_PUBLIC_SUPABASE_URL and
              NEXT_PUBLIC_SUPABASE_ANON_KEY to enable sign-in.
            </p>
          )}
          {error && (
            <p className="mt-4 rounded-lg border border-red-200 bg-red-50 px-3 py-2 text-xs text-red-700">
              {error}
            </p>
          )}
          <form className="mt-7 space-y-4" onSubmit={onSubmit}>
            <label className="block text-xs font-semibold">
              Email Address
              <div className="relative mt-2 ">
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
              <div className="relative mt-2">
                <LockKeyhole className="absolute left-3 top-1/2 -translate-y-1/2 text-slate-400" size={15} />
                <input
                  required
                  type={show ? "text" : "password"}
                  placeholder="Enter your password"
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
            <div className="flex items-center justify-between text-[11px]">
              <label className="flex items-center gap-2 text-slate-500">
                <input type="checkbox" />
                Remember me
              </label>
              <Link className="font-semibold text-blue-600" href="/forgot-password">
                Forgot password?
              </Link>
            </div>
            <button className="btn btn-primary w-full" disabled={busy}>
              {busy ? "Signing in…" : "Sign In"} <ArrowRight size={14} />
            </button>
          </form>
          <div className="my-5 flex items-center gap-3 text-[10px] text-slate-400">
            <span className="h-px flex-1 bg-slate-200" />
            Or continue with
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
              title={walletAvailable() ? "" : "Install Phantom wallet"}
            >
              <Wallet size={15} /> Wallet
            </button>
          </div>
          {!walletAvailable() && (
            <p className="mt-2 text-center text-[10px] text-slate-400">
              Wallet sign-in requires Phantom or a compatible Solana wallet extension.
            </p>
          )}
          <p className="mt-7 text-center text-xs text-slate-500">
            Don’t have an account?{" "}
            <Link className="font-semibold text-blue-600" href="/signup">
              Sign up
            </Link>
          </p>
        </div>
      </section>
      <aside className="relative hidden overflow-hidden bg-gradient-to-br from-blue-50 via-[#eaf2ff] to-white p-12 md:flex md:items-center">
        <div className="absolute right-10 top-14 h-72 w-72 rounded-full bg-blue-200/50 blur-3xl" />
        <div className="relative mx-auto max-w-sm">
          <div className="mb-14 flex h-44 items-end justify-center gap-4">
            {[50, 85, 120, 160, 115, 145].map((h, i) => (
              <div
                key={i}
                style={{ height: h }}
                className="w-7 rounded-t-full bg-gradient-to-t from-blue-500/20 to-blue-500/70 shadow-lg shadow-blue-300/30"
              />
            ))}
          </div>
          <h2 className="text-3xl font-bold">
            Smarter Research
            <br />
            for a Safer Solana
          </h2>
          <p className="mt-4 text-sm leading-6 text-slate-600">
            Get the insights you need to make informed decisions.
          </p>
          <div className="mt-9 flex gap-3 text-xs text-blue-700">
            <ShieldCheck /> Evidence-led insights <BarChart3 />
          </div>
        </div>
      </aside>
    </main>
  );
}

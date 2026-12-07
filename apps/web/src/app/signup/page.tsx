"use client";
import { useState } from "react";
import Link from "next/link";
import { ArrowRight, Eye, EyeOff, Mail, LockKeyhole, UserRound, Layers } from "lucide-react";
export default function Signup() {
  const [show, setShow] = useState(false);
  return (
    <main className="grid min-h-screen bg-white md:grid-cols-2">
      <section className="flex items-center justify-center px-6 py-10">
        <div className="w-full max-w-[390px]">
          <Link href="/" className="mb-10 flex items-center gap-2 text-lg font-extrabold">
            <span className="grid h-8 w-8 place-items-center rounded-full bg-blue-600 text-white">
              »
            </span>
            SwapWise
          </Link>
          <h1 className="text-3xl font-extrabold">Create Account</h1>
          <p className="mt-2 text-sm text-slate-500">
            Join SwapWise and start your Solana research journey.
          </p>
          <form
            className="mt-6 space-y-3"
            onSubmit={(e) => {
              e.preventDefault();
              alert("Account creation is not connected yet.");
            }}
          >
            <label className="block text-xs font-bold">
              Full Name
              <div className="relative mt-1.5">
                <UserRound className="absolute left-3 top-3 text-slate-400" size={15} />
                <input required placeholder="Your name" className="field pl-9" />
              </div>
            </label>
            <label className="block text-xs font-bold">
              Email Address
              <div className="relative mt-1.5">
                <Mail className="absolute left-3 top-3 text-slate-400" size={15} />
                <input required type="email" placeholder="you@example.com" className="field pl-9" />
              </div>
            </label>
            <label className="block text-xs font-bold">
              Password
              <div className="relative mt-1.5">
                <LockKeyhole className="absolute left-3 top-3 text-slate-400" size={15} />
                <input
                  required
                  minLength={8}
                  type={show ? "text" : "password"}
                  placeholder="Create a password"
                  className="field pl-9 pr-10"
                />
                <button
                  type="button"
                  onClick={() => setShow(!show)}
                  className="absolute right-3 top-3 text-slate-400"
                >
                  {show ? <EyeOff size={15} /> : <Eye size={15} />}
                </button>
              </div>
            </label>
            <label className="block text-xs font-bold">
              Confirm Password
              <input
                required
                minLength={8}
                type="password"
                placeholder="Confirm your password"
                className="field mt-1.5"
              />
            </label>
            <button className="btn btn-primary mt-2 w-full">
              Create Account <ArrowRight size={14} />
            </button>
          </form>
          <div className="my-4 flex items-center gap-3 text-[10px] text-slate-400">
            <span className="h-px flex-1 bg-slate-200" />
            Or sign up with
            <span className="h-px flex-1 bg-slate-200" />
          </div>
          <div className="grid grid-cols-2 gap-3">
            <button className="btn btn-outline">Google</button>
            <button className="btn btn-outline">Wallet</button>
          </div>
          <p className="mt-6 text-center text-xs text-slate-500">
            Already have an account?{" "}
            <Link className="font-bold text-blue-600" href="/login">
              Sign in
            </Link>
          </p>
          <p className="mt-4 text-center text-[10px] text-slate-400">
            Demo UI — authentication is not connected.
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
          <h2 className="text-3xl font-extrabold">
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

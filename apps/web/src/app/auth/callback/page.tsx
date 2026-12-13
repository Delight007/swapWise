"use client";

import { useEffect } from "react";
import { useRouter } from "next/navigation";
import { getSupabase } from "@/lib/supabase";

/// OAuth/magic-link landing: exchanges the code for a session, then
/// redirects into the app.
export default function AuthCallbackPage() {
  const router = useRouter();
  useEffect(() => {
    const sb = getSupabase();
    if (!sb) {
      router.replace("/login");
      return;
    }
    const url = new URL(window.location.href);
    const code = url.searchParams.get("code");
    if (code) {
      sb.auth.exchangeCodeForSession(code).finally(() => router.replace("/overview"));
    } else {
      router.replace("/overview");
    }
  }, [router]);
  return (
    <main className="grid min-h-screen place-items-center text-sm text-slate-500">
      Completing sign-in…
    </main>
  );
}

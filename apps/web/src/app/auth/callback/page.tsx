"use client";

import { useEffect } from "react";
import { useRouter } from "next/navigation";
import { getSupabase } from "@/lib/supabase";
import { AuthSplash } from "@/components/auth-splash";

/// OAuth/magic-link landing: exchanges the code for a session, then
/// redirects into the app behind the branded splash.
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
      sb.auth
        .exchangeCodeForSession(code)
        .then(() => setTimeout(() => router.replace("/overview"), 900));
    } else {
      setTimeout(() => router.replace("/overview"), 600);
    }
  }, [router]);
  return <AuthSplash label="Completing sign-in…" />;
}

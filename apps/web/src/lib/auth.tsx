"use client";

import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useState,
  type ReactNode,
} from "react";
import type { Session, User } from "@supabase/supabase-js";
import { getSupabase, supabaseConfigured } from "./supabase";

export interface WalletSession {
  accessToken: string;
  walletAddress: string;
  userId: string | null;
}

interface AuthState {
  configured: boolean;
  session: Session | null;
  user: User | null;
  walletSession: WalletSession | null;
  loading: boolean;
  /// Unified bearer token for the Rust API — Supabase JWT or wallet JWT.
  accessToken: string | null;
  signIn: (email: string, password: string) => Promise<{ error: string | null }>;
  signUp: (
    email: string,
    password: string,
    displayName?: string,
  ) => Promise<{ error: string | null }>;
  signInWithGoogle: () => Promise<{ error: string | null }>;
  signOut: () => Promise<void>;
  setWalletSession: (s: WalletSession | null) => void;
}

const AuthContext = createContext<AuthState | null>(null);

const WALLET_TOKEN_KEY = "swapwise.wallet.token";
const WALLET_ADDR_KEY = "swapwise.wallet.address";

export function AuthProvider({ children }: { children: ReactNode }) {
  const [session, setSession] = useState<Session | null>(null);
  const [loading, setLoading] = useState(true);
  const [walletSession, setWalletSessionState] = useState<WalletSession | null>(() => {
    // Restore persisted wallet session (client-only; SSR-safe via typeof guard).
    if (typeof window === "undefined") return null;
    try {
      const t = localStorage.getItem(WALLET_TOKEN_KEY);
      const a = localStorage.getItem(WALLET_ADDR_KEY);
      if (!t || !a) return null;
      let userId: string | null = null;
      try {
        const part = t.split(".")[1];
        if (part) {
          const payload = JSON.parse(atob(part));
          userId = typeof payload.sub === "string" ? payload.sub : null;
        }
      } catch {
        /* ignore */
      }
      return { accessToken: t, walletAddress: a, userId };
    } catch {
      return null;
    }
  });

  useEffect(() => {
    const sb = getSupabase();
    if (!sb) {
      const id = setTimeout(() => setLoading(false), 0);
      return () => clearTimeout(id);
    }
    // onAuthStateChange emits INITIAL_SESSION immediately — no separate
    // getSession() call needed.
    let first = true;
    const { data: sub } = sb.auth.onAuthStateChange((_e, s) => {
      setSession(s);
      if (first) {
        first = false;
        setLoading(false);
      }
    });
    return () => sub.subscription.unsubscribe();
  }, []);

  const setWalletSession = useCallback((s: WalletSession | null) => {
    setWalletSessionState(s);
    try {
      if (s) {
        localStorage.setItem(WALLET_TOKEN_KEY, s.accessToken);
        localStorage.setItem(WALLET_ADDR_KEY, s.walletAddress);
      } else {
        localStorage.removeItem(WALLET_TOKEN_KEY);
        localStorage.removeItem(WALLET_ADDR_KEY);
      }
    } catch {
      /* ignore */
    }
  }, []);

  const signIn = useCallback(async (email: string, password: string) => {
    const sb = getSupabase();
    if (!sb) return { error: "Auth is not configured." };
    const { error } = await sb.auth.signInWithPassword({ email, password });
    return { error: error?.message ?? null };
  }, []);

  const signUp = useCallback(async (email: string, password: string, displayName?: string) => {
    const sb = getSupabase();
    if (!sb) return { error: "Auth is not configured." };
    const { error } = await sb.auth.signUp({
      email,
      password,
      options: { data: { display_name: displayName } },
    });
    return { error: error?.message ?? null };
  }, []);

  const signInWithGoogle = useCallback(async () => {
    const sb = getSupabase();
    if (!sb) return { error: "Auth is not configured." };
    const { error } = await sb.auth.signInWithOAuth({
      provider: "google",
      options: { redirectTo: `${window.location.origin}/auth/callback` },
    });
    return { error: error?.message ?? null };
  }, []);

  const signOut = useCallback(async () => {
    const sb = getSupabase();
    setWalletSession(null);
    if (sb) await sb.auth.signOut();
    setSession(null);
  }, [setWalletSession]);

  const accessToken = session?.access_token ?? walletSession?.accessToken ?? null;

  const value = useMemo<AuthState>(
    () => ({
      configured: supabaseConfigured || Boolean(process.env.NEXT_PUBLIC_WALLET_AUTH !== "false"),
      session,
      user: session?.user ?? null,
      walletSession,
      loading,
      accessToken,
      signIn,
      signUp,
      signInWithGoogle,
      signOut,
      setWalletSession,
    }),
    [
      session,
      walletSession,
      loading,
      accessToken,
      signIn,
      signUp,
      signInWithGoogle,
      signOut,
      setWalletSession,
    ],
  );

  return <AuthContext.Provider value={value}>{children}</AuthContext.Provider>;
}

export function useAuth(): AuthState {
  const ctx = useContext(AuthContext);
  if (!ctx) throw new Error("useAuth must be used within AuthProvider");
  return ctx;
}

"use client";

/**
 * Local investigation history — records which token pages the user visited.
 * Stored in localStorage (no backend dependency); the Activity page reads it.
 * Honest scope: this is *device-local* history, not synced account data.
 */

export interface ActivityEntry {
  mint: string;
  visitedAt: string; // ISO
}

const KEY = "swapwise.activity";
const MAX = 50;

export function recordInvestigation(mint: string): void {
  if (typeof window === "undefined") return;
  try {
    const raw = localStorage.getItem(KEY);
    const list: ActivityEntry[] = raw ? JSON.parse(raw) : [];
    const next = [{ mint, visitedAt: new Date().toISOString() }, ...list.filter((e) => e.mint !== mint)].slice(0, MAX);
    localStorage.setItem(KEY, JSON.stringify(next));
  } catch {
    /* ignore */
  }
}

export function getActivity(): ActivityEntry[] {
  if (typeof window === "undefined") return [];
  try {
    const raw = localStorage.getItem(KEY);
    return raw ? (JSON.parse(raw) as ActivityEntry[]) : [];
  } catch {
    return [];
  }
}

export function clearActivity(): void {
  try {
    localStorage.removeItem(KEY);
  } catch {
    /* ignore */
  }
}

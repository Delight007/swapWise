/**
 * Parses investigation handoff params (`?mint=...&pool=...`) from the token
 * page. Pure function — unit-testable. Invalid/missing values are dropped,
 * never guessed.
 */

// Base58 alphabet (Solana) — same character set as the backend validator,
// length-only check here since full decode lives in the API.
const BASE58 = /^[1-9A-HJ-NP-Za-km-z]+$/;

export interface InvestigationParams {
  mint?: string;
  pool?: string;
}

function validAddress(v: string | null): v is string {
  return v != null && v.length >= 32 && v.length <= 44 && BASE58.test(v);
}

export function isSolanaAddress(v: string): boolean {
  return validAddress(v);
}

export function parseInvestigationParams(get: (key: string) => string | null): InvestigationParams {
  const out: InvestigationParams = {};
  const mint = get("mint");
  const pool = get("pool");
  if (validAddress(mint)) out.mint = mint;
  if (validAddress(pool)) out.pool = pool;
  return out;
}

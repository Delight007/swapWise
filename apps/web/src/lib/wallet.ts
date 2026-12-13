"use client";

import { walletChallenge, walletVerify } from "./api";
import type { WalletSession } from "./auth";

interface PhantomProvider {
  isPhantom?: boolean;
  connect: () => Promise<{ publicKey: { toString(): string } }>;
  signMessage: (message: Uint8Array, display?: string) => Promise<{ signature: Uint8Array }>;
  disconnect?: () => Promise<void>;
}

declare global {
  interface Window {
    phantom?: { solana?: PhantomProvider };
    solana?: PhantomProvider;
  }
}

export function getPhantom(): PhantomProvider | null {
  return window.phantom?.solana ?? window.solana ?? null;
}

export function walletAvailable(): boolean {
  return typeof window !== "undefined" && Boolean(getPhantom());
}

/// Full wallet sign-in: connect → challenge → signMessage → verify → session.
export async function walletSignIn(): Promise<WalletSession> {
  const provider = getPhantom();
  if (!provider) throw new Error("No Solana wallet detected. Install Phantom to continue.");
  const { publicKey } = await provider.connect();
  const address = publicKey.toString();

  const challenge = await walletChallenge(address);
  const messageBytes = new TextEncoder().encode(challenge.message);
  const { signature } = await provider.signMessage(messageBytes, "utf8");
  const signatureB58 = bs58Encode(signature);

  const res = await walletVerify(address, challenge.nonce, signatureB58);
  return {
    accessToken: res.accessToken,
    walletAddress: res.walletAddress,
    userId: res.userId,
  };
}

/// Sign a fresh challenge for linking this wallet to the logged-in account.
export async function walletLinkSignature(
  address: string,
): Promise<{ nonce: string; signature: string }> {
  const provider = getPhantom();
  if (!provider) throw new Error("No Solana wallet detected.");
  const challenge = await walletChallenge(address);
  const messageBytes = new TextEncoder().encode(challenge.message);
  const { signature } = await provider.signMessage(messageBytes, "utf8");
  return { nonce: challenge.nonce, signature: bs58Encode(signature) };
}

// Minimal base58 encoder (no dependency — signature is 64 bytes).
const ALPHABET = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
function bs58Encode(bytes: Uint8Array): string {
  let zeros = 0;
  while (zeros < bytes.length && bytes[zeros] === 0) zeros++;
  const digits: number[] = [];
  for (let i = zeros; i < bytes.length; i++) {
    let carry = bytes[i]!;
    for (let j = 0; j < digits.length; j++) {
      carry += digits[j]! << 8;
      digits[j] = carry % 58;
      carry = (carry / 58) | 0;
    }
    while (carry > 0) {
      digits.push(carry % 58);
      carry = (carry / 58) | 0;
    }
  }
  let out = ALPHABET[0]!.repeat(zeros);
  for (let i = digits.length - 1; i >= 0; i--) out += ALPHABET[digits[i]!]!;
  return out;
}

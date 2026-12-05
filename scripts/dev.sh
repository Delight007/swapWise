#!/usr/bin/env bash
# SwapWise local development — starts web and API together.
# Requires: Node.js (>=20.9) + pnpm, Rust stable toolchain.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

cleanup() {
  kill 0 2>/dev/null || true
}
trap cleanup EXIT INT TERM

pnpm dev &
cargo run --manifest-path services/api/Cargo.toml &

wait

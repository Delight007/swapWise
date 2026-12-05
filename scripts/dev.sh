#!/usr/bin/env bash
# SwapWise local development — starts web and API together.
# Requires: Node.js >= 20.9 (see .nvmrc) + pnpm, Rust stable toolchain.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

# Locate a usable Node.js installation without requiring shell profile changes.
# Preference order: user-local install (~/tools/node), nvm, fnm, mise, then PATH.
find_node_bin() {
  local candidates=(
    "$HOME/tools/node/bin"
    "$HOME/.nvm/versions/node/$(cat .nvmrc 2>/dev/null || echo stable)/bin"
    "$HOME/.local/share/fnm"  # fnm uses aliases; resolved below if present
    "$HOME/.local/share/mise/installs/node"
  )
  for dir in "${candidates[@]}"; do
    if [[ -x "$dir/node" ]]; then
      echo "$dir"
      return 0
    fi
  done
  # fnm: pick the default or .nvmrc-matching version
  if command -v fnm >/dev/null 2>&1; then
    local fnm_dir
    fnm_dir="$(fnm env --shell bash 2>/dev/null | grep -o 'FNM_DIR="[^"]*"' | cut -d'"' -f2 || true)"
    if [[ -n "$fnm_dir" && -d "$fnm_dir" ]]; then
      local latest
      latest="$(ls -1 "$fnm_dir"/node-versions 2>/dev/null | sort -V | tail -1 || true)"
      if [[ -n "$latest" && -x "$fnm_dir/node-versions/$latest/installation/bin/node" ]]; then
        echo "$fnm_dir/node-versions/$latest/installation/bin"
        return 0
      fi
    fi
  fi
  return 1
}

NODE_BIN="$(find_node_bin || true)"
if [[ -n "$NODE_BIN" ]]; then
  export PATH="$NODE_BIN:$PATH"
fi

if ! command -v node >/dev/null 2>&1; then
  echo "error: Node.js not found. Install Node $(cat .nvmrc 2>/dev/null || echo '>=20.9') and pnpm." >&2
  echo "hint: user-local install lives at ~/tools/node/bin (see README)." >&2
  exit 1
fi

if ! command -v pnpm >/dev/null 2>&1; then
  echo "error: pnpm not found on PATH." >&2
  exit 1
fi

cleanup() {
  kill 0 2>/dev/null || true
}
trap cleanup EXIT INT TERM

pnpm dev &
cargo run --manifest-path services/api/Cargo.toml &

wait

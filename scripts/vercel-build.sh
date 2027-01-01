#!/usr/bin/env bash
# Builds the browser package from the engine, then the table. Vercel's machines come without Rust.
set -euo pipefail
cd "$(dirname "$0")/.."

if ! command -v cargo >/dev/null; then
  curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable
fi
export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$HOME/.cargo/bin:$PATH"
rustup target add wasm32-unknown-unknown
if ! command -v wasm-pack >/dev/null; then
  curl -sSf https://rustwasm.github.io/wasm-pack/installer/init.sh | sh
fi

wasm-pack build wasm --target web --release --out-dir ../ui/pkg
npm run build --prefix ui

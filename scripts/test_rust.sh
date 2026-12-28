#!/usr/bin/env bash
# Build examples/trade.rs and run it on the mock exchange. No real exchange is contacted.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
target="${CARGO_TARGET_DIR:-$root/target}"
cargo build --quiet --manifest-path "$root/Cargo.toml" --example trade
EXCHANGE=bybit API_KEY=test-key API_SECRET=test-secret \
    "$root/scripts/mock_exchange.sh" "$target/debug/examples/trade"

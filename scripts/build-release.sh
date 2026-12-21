#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "== Rust CLI + MCP (release) =="
cargo build --release -p keywrapr-audit -p keywrapr-mcp

echo "== @keywrapr/shield native (release) =="
(cd crates/keywrapr-node && npm run build)

echo "Built: target/release/keywrapr, keywrapr-mcp; crates/keywrapr-node/*.node (gitignored)"
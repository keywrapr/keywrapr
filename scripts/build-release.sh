#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "== Rust CLI + MCP (release) =="
cargo build --release -p zynx-audit -p zynx-mcp

echo "== @zynx/shield native (release) =="
(cd crates/zynx-node && npm run build)

echo "Built: target/release/zynx, zynx-mcp; crates/zynx-node/*.node (gitignored)"
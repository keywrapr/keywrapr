#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release -p zynx-audit -p zynx-mcp
echo "Built: target/release/zynx and target/release/zynx-mcp"
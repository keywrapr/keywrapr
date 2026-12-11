#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "== cargo test --workspace =="
cargo test --workspace

echo "== cargo clippy =="
cargo clippy --workspace -- -D warnings

echo "== @zynx/shield npm test =="
(cd crates/zynx-node && npm test)

echo "== blank-client test =="
(cd examples/blank-client && npm test)

echo "check-release: OK"
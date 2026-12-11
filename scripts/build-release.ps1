# Build release binaries for Zynx (Windows host)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")

Write-Host "== Rust CLI + MCP (release) =="
cargo build --release -p zynx-audit -p zynx-mcp

Write-Host "== @zynx/shield native (release) =="
Push-Location crates\zynx-node
npm run build
Pop-Location

Write-Host "Built:"
Write-Host "  target\release\zynx.exe"
Write-Host "  target\release\zynx-mcp.exe"
Write-Host "  crates\zynx-node\zynx-node.*.node (local, gitignored)"
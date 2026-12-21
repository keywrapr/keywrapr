# Build release binaries for Keywrapr (Windows host)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")

Write-Host "== Rust CLI + MCP (release) =="
cargo build --release -p keywrapr-audit -p keywrapr-mcp

Write-Host "== @keywrapr/shield native (release) =="
Push-Location crates\keywrapr-node
npm run build
Pop-Location

Write-Host "Built:"
Write-Host "  target\release\keywrapr.exe"
Write-Host "  target\release\keywrapr-mcp.exe"
Write-Host "  crates\keywrapr-node\keywrapr-node.*.node (local, gitignored)"
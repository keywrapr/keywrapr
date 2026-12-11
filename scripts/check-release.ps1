# Zynx — gate qualité avant tag release
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")

Write-Host "== cargo test --workspace =="
cargo test --workspace

Write-Host "== cargo clippy =="
cargo clippy --workspace -- -D warnings

Write-Host "== @zynx/shield npm test =="
Push-Location crates\zynx-node
npm test
Pop-Location

Write-Host "== blank-client test =="
Push-Location examples\blank-client
npm test
Pop-Location

Write-Host "check-release: OK"
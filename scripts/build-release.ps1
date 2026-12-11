# Build release binaries for Zynx (Windows host)
$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot + "\.."
cargo build --release -p zynx-audit -p zynx-mcp
Write-Host "Built:"
Write-Host "  target\release\zynx.exe"
Write-Host "  target\release\zynx-mcp.exe"
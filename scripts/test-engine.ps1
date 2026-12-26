# P1 骨架：Engine 单测；完整 fixture 场景验收在 P3/P5/P6 实现（规格 14.1.1）
$ErrorActionPreference = "Stop"
Set-Location (Split-Path -Parent $PSScriptRoot)
cargo test -p maingodspace-engine --offline
if ($LASTEXITCODE -ne 0) { Write-Error "test-engine 失败"; exit $LASTEXITCODE }
exit 0

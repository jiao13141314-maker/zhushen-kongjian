# P1 骨架：AI 网关单测；fixture 回放闭环在 P4 实现（规格 14.1.1）
$ErrorActionPreference = "Stop"
Set-Location (Split-Path -Parent $PSScriptRoot)
cargo test -p maingodspace-ai --offline
if ($LASTEXITCODE -ne 0) { Write-Error "test-ai 失败"; exit $LASTEXITCODE }
exit 0

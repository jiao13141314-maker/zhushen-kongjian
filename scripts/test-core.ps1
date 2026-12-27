# P1 可运行：Core 纯规则单元测试（断网，规格 19 / 验收 18）
$ErrorActionPreference = "Stop"
Set-Location (Split-Path -Parent $PSScriptRoot)
cargo test -p maingodspace-core --offline
if ($LASTEXITCODE -ne 0) { Write-Error "test-core 失败"; exit $LASTEXITCODE }
exit 0

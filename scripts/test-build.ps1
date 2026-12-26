# P1 骨架：workspace 编译检查；Windows EXE 打包验证在 P7 的 Windows 环境执行
$ErrorActionPreference = "Stop"
Set-Location (Split-Path -Parent $PSScriptRoot)
cargo check --workspace --offline
if ($LASTEXITCODE -ne 0) { Write-Error "test-build 失败"; exit $LASTEXITCODE }
exit 0

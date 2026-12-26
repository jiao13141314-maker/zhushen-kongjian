# Windows EXE / 安装包构建：P7 在 Windows + MSVC + WebView2 环境实现并验证（当前 not_verified）
$ErrorActionPreference = "Stop"
Set-Location (Split-Path -Parent $PSScriptRoot)
cargo check --workspace --offline
if ($LASTEXITCODE -ne 0) { Write-Error "workspace 检查失败"; exit $LASTEXITCODE }
Write-Warning "build-windows 尚未产出 EXE：当前为 P1 骨架，Windows Tauri 2 打包为 not_verified（见 docs/DECISIONS.md D-001）"
exit 2

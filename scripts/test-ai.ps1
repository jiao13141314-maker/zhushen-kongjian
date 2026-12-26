# P4 可运行：AI 网关单测、结构化输出、提示词、上下文裁剪与 fixture 回放（断网，验收 14 / 32 / 47）
$ErrorActionPreference = "Stop"
Set-Location (Split-Path -Parent $PSScriptRoot)
cargo test -p maingodspace-ai --offline
if ($LASTEXITCODE -ne 0) { Write-Error "test-ai 失败"; exit $LASTEXITCODE }
exit 0

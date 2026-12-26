# 重录 fixture（规格 6.5）：按过期清单重录并覆盖 recordings，会产生 API 费用，需显式确认
param(
    [string]$Mode = "",
    [string]$Confirm = "",
    [string]$Requests = "",
    [switch]$BumpEpoch
)
$ErrorActionPreference = "Stop"
Set-Location (Split-Path -Parent $PSScriptRoot)
if ($Mode -ne "--from-live") {
    Write-Error "refixture.ps1 需显式传入 --from-live 才会重录（会产生 API 费用）"
    exit 2
}
if ($Confirm -ne "--confirm") {
    Write-Error "refixture.ps1 需显式传入 --confirm 确认将产生 API 费用；用法：scripts/refixture.ps1 --from-live --confirm --requests <待重录请求.jsonl> [--bump-epoch]"
    exit 2
}
Write-Warning "即将调用真实 AI API 重录 fixture，会产生费用；API 密钥从环境变量 MGS_AI_API_KEY 读取，不写入 recordings。"
$extra = @()
if (-not [string]::IsNullOrEmpty($Requests)) { $extra += @("--requests", $Requests) }
if ($BumpEpoch) { $extra += "--bump-epoch" }
& cargo run --offline -q -p maingodspace-ai --bin refixture -- --from-live --confirm @extra
if ($LASTEXITCODE -ne 0) { Write-Error "refixture 失败"; exit $LASTEXITCODE }
exit 0

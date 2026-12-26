# 重录 fixture（规格 6.5）：P4 实现；调用真实 API 会花钱，需显式 --from-live 确认
param([string]$Mode = "")
if ($Mode -ne "--from-live") {
    Write-Error "refixture.ps1 需显式传入 --from-live 才会重录（会产生 API 费用）"
    exit 2
}
Write-Error "refixture --from-live 尚未实现：P4 AI 网关完成后可用"
exit 2

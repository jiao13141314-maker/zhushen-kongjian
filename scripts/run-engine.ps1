# Engine 终端独立跑完一局（验收 2；规格 2.5 / 14.1.1）
# 用法：scripts/run-engine.ps1 --provider fixture [--world W01] [--seed 42] [--out logs/run.jsonl] [--strict] [--save-dir <dir>] [--resume]
$ErrorActionPreference = "Stop"
Set-Location (Split-Path -Parent $PSScriptRoot)
$World = "W01"
$Seed = 42
$Provider = "fixture"
$Out = ""
$SaveDir = ""
$Resume = $false
$Strict = $false
for ($i = 0; $i -lt $args.Count; $i++) {
    $key = $args[$i].TrimStart('-').ToLowerInvariant()
    switch ($key) {
        "world" { $i++; $World = $args[$i] }
        "seed" { $i++; $Seed = [int]$args[$i] }
        "provider" { $i++; $Provider = $args[$i] }
        "out" { $i++; $Out = $args[$i] }
        "save-dir" { $i++; $SaveDir = $args[$i] }
        "resume" { $Resume = $true }
        "strict" { $Strict = $true }
        default { Write-Error "未知参数：$($args[$i])"; exit 2 }
    }
}
if ($Provider -ne "fixture") {
    Write-Error "当前 Engine CLI 仅支持 fixture provider；live 经 packages/ai 的 AiGateway 与 refixture 使用"
    exit 2
}
if ([string]::IsNullOrEmpty($Out)) { $Out = "logs/run_$($World)_$Seed.jsonl" }
$cargoArgs = @("run", "--offline", "-q", "-p", "maingodspace-engine", "--",
    "--world", $World, "--seed", "$Seed", "--provider", "fixture", "--out", $Out)
if ($Strict) { $cargoArgs += "--strict" }
if (-not [string]::IsNullOrEmpty($SaveDir)) { $cargoArgs += @("--save-dir", $SaveDir) }
if ($Resume) { $cargoArgs += "--resume" }
& cargo @cargoArgs
if ($LASTEXITCODE -ne 0) { Write-Error "Engine 运行失败"; exit $LASTEXITCODE }
exit 0

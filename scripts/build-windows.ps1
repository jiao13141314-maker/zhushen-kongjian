# Windows 桌面端与自动更新包构建：需 MSVC + WebView2 + Node.js + Tauri CLI。
# 注意：Tauri 2 updater 的签名不可关闭；签名私钥只能通过环境变量提供，禁止入库。
# 本脚本在 Linux 沙箱中无法执行（not_verified，见 docs/DECISIONS.md D-001 / D-009）。
param(
    [string]$Version = "0.4.0"
)
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

# 1. 断网验证 Engine/Core/AI workspace
& cargo check --workspace --offline
if ($LASTEXITCODE -ne 0) { Write-Error "workspace 检查失败"; exit $LASTEXITCODE }

# 2. 校验签名私钥来源（.env 文件对 Tauri signer 无效，必须进程环境变量）
$hasInline = -not [string]::IsNullOrWhiteSpace($env:TAURI_SIGNING_PRIVATE_KEY)
$hasPath = -not [string]::IsNullOrWhiteSpace($env:TAURI_SIGNING_PRIVATE_KEY_PATH)
if (-not $hasInline -and -not $hasPath) {
    Write-Error "缺少 updater 签名私钥：请设置 TAURI_SIGNING_PRIVATE_KEY（密钥文件内容）或 TAURI_SIGNING_PRIVATE_KEY_PATH（密钥文件路径）；私钥禁止写入仓库或 .env。"
    exit 2
}
if ($hasPath -and -not $hasInline) {
    # tauri build / bundle 只读取 TAURI_SIGNING_PRIVATE_KEY（可为密钥内容或文件路径）；
    # TAURI_SIGNING_PRIVATE_KEY_PATH 仅用于 signer sign，这里统一注入给构建进程。
    $env:TAURI_SIGNING_PRIVATE_KEY = (Get-Content -Raw -Encoding UTF8 $env:TAURI_SIGNING_PRIVATE_KEY_PATH).Trim()
}
if (-not [string]::IsNullOrWhiteSpace($env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD)) {
    Write-Host "已检测到带密码的签名私钥（TAURI_SIGNING_PRIVATE_KEY_PASSWORD）。"
}

# 3. 前端依赖与构建
$desktop = Join-Path $root "apps\desktop"
Set-Location $desktop
if (-not (Test-Path "node_modules")) {
    & npm install --allow-remote=all
    if ($LASTEXITCODE -ne 0) { Write-Error "npm install 失败"; exit $LASTEXITCODE }
}
& npm run build
if ($LASTEXITCODE -ne 0) { Write-Error "前端构建失败"; exit $LASTEXITCODE }

# 4. Tauri 原生打包（tauri.conf.json 已开启 bundle.createUpdaterArtifacts）
& npm run tauri build
if ($LASTEXITCODE -ne 0) { Write-Error "Tauri Windows 打包失败"; exit $LASTEXITCODE }

# 5. 检查更新签名产物
# Tauri 2 从 apps\desktop 执行构建时，产物落在 apps\desktop\src-tauri\target\release\bundle
$sigFiles = @(Get-ChildItem -Path (Join-Path $root "apps\desktop\src-tauri\target\release\bundle") -Filter "*.sig" -Recurse -ErrorAction SilentlyContinue)
if ($sigFiles.Count -eq 0) {
    Write-Error "未找到 .sig 更新签名产物：请确认 bundle.createUpdaterArtifacts 已开启且签名私钥有效。"
    exit 3
}
Write-Host "打包完成，生成 $($sigFiles.Count) 个 .sig 签名文件。"
Write-Host "下一步：scripts/generate-latest-json.ps1 -Version $Version -BundleUrl <发行版下载 URL> 生成 latest.json，"
Write-Host "        并把 latest.json 与 .zip/.sig 一起上传到 GitHub Releases。"
exit 0

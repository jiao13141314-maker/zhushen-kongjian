# Windows 桌面端与自动更新包构建：需 MSVC + WebView2 + Node.js + Tauri CLI。
# 注意：Tauri 2 updater 的签名不可关闭；签名私钥只能通过环境变量提供，禁止入库。
# 本脚本在 Linux 沙箱中无法执行（not_verified，见 docs/DECISIONS.md D-001 / D-009）。
param(
    [string]$Version = "0.15.3"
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
    Write-Error "缺少 apps/desktop/node_modules；请先在带 npm 的终端安装依赖。"
    exit 2
}
# 本机 Node 自带目录只有 node.exe，没有 npm；直接调用本地 tsc / vite 入口，等价于 npm run build。
& .\node_modules\.bin\tsc.cmd --noEmit
if ($LASTEXITCODE -ne 0) { Write-Error "TypeScript 检查失败"; exit $LASTEXITCODE }
& .\node_modules\.bin\vite.cmd build
if ($LASTEXITCODE -ne 0) { Write-Error "前端构建失败"; exit $LASTEXITCODE }

# 4. Tauri 原生打包（tauri.conf.json 已开启 bundle.createUpdaterArtifacts）
# Tauri 2 的 Windows 更新产物是 NSIS 安装包本身（MainGodSpace_<版本>_x64-setup.exe + 同名 .sig），不再有 .zip。
# 只打 nsis：同一轮里同时打 msi 与 nsis 时，exe 里的 __TAURI_BUNDLE_TYPE 标记只够打一次补丁，后打的包会带错类型，自动更新会认错安装方式。
# 用空的管道 stdin 运行：tauri 在交互终端里会弹 Password: 提示（无口令私钥直接回车即可），这里直接按无口令处理，避免脚本卡在提示上。
# 直接调本地 tauri.cmd：经 npm run 传 --bundles 会被 npm 吃掉参数（实测只剩 build nsis）。
$null | & (Join-Path $desktop "node_modules\.bin\tauri.cmd") build --bundles nsis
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
Write-Host "        并把 latest.json 与 nsis\*_x64-setup.exe、*_x64-setup.exe.sig 一起上传到 GitHub Releases。"
exit 0

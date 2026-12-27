# 从 Tauri 打包产物生成 updater 发布清单 latest.json（签名文件 .sig 不可省略）
param(
    [Parameter(Mandatory = $true)][string]$Version,
    [Parameter(Mandatory = $true)][string]$BundleUrl,
    [string]$Notes = "主神空间桌面端更新",
    [string]$BundleDir = "apps\desktop\src-tauri\target\release\bundle",
    [string]$Out = "latest.json"
)
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$searchDir = if ([System.IO.Path]::IsPathRooted($BundleDir)) { $BundleDir } else { Join-Path $root $BundleDir }
if (-not (Test-Path $searchDir)) {
    Write-Error "找不到打包目录：$searchDir；请先运行 scripts/build-windows.ps1。"
    exit 2
}
$BundleUrl = $BundleUrl.TrimEnd('/')
$platforms = @{}

# Tauri 2 的 Windows 更新产物是 NSIS 安装包本身：*_x64-setup.exe + 同名 .sig（不再生成 .zip）。
# 仍兼容 v1 风格的 .zip + .sig；同一平台只收录一个，NSIS .exe 优先。
$candidates = @()
$candidates += @(Get-ChildItem -Path $searchDir -Filter "*-setup.exe" -Recurse | Where-Object { $_.Name -notmatch "\.sig$" })
$candidates += @(Get-ChildItem -Path $searchDir -Filter "*.zip" -Recurse)

# 旧版本安装包与新版本同目录并存时，只收录文件名含本次 -Version 的产物，避免 latest.json 指向旧包。
$versionMatched = @($candidates | Where-Object { $_.Name -like "*$Version*" })
if ($versionMatched.Count -gt 0) {
    $candidates = $versionMatched
} else {
    Write-Warning "未找到文件名包含版本 $Version 的更新包，回退为扫描目录内全部产物。"
}

foreach ($artifact in $candidates) {
    $sigPath = "$($artifact.FullName).sig"
    if (-not (Test-Path $sigPath)) {
        Write-Warning "跳过未签名产物：$($artifact.FullName)（缺少 .sig）"
        continue
    }
    $name = $artifact.Name
    $arch = if ($name -match "aarch64|arm64") { "aarch64" } elseif ($name -match "x86_64|x64") { "x86_64" } else { "" }
    if ([string]::IsNullOrEmpty($arch)) { Write-Warning "无法识别架构：$name"; continue }
    $key = ""
    if ($name -match "msi|nsis|windows|setup\.exe$") { $key = "windows-$arch" }
    elseif ($name -match "dmg|macos|app") { $key = "macos-$arch" }
    elseif ($name -match "AppImage|deb|rpm|linux") { $key = "linux-$arch" }
    if ([string]::IsNullOrEmpty($key)) { Write-Warning "无法识别平台：$name"; continue }
    if ($platforms.ContainsKey($key)) { Write-Warning "平台 $key 已有产物，保留先找到的：$name"; continue }

    $signature = (Get-Content -Raw -Encoding UTF8 $sigPath).Trim()
    $platforms[$key] = @{
        url = "$BundleUrl/$([System.Uri]::EscapeDataString($name))"
        signature = $signature
    }
    Write-Host "已收录 $key -> $name"
}

if ($platforms.Count -eq 0) {
    Write-Error "未找到带有效 .sig 的更新包，无法生成 latest.json。"
    exit 3
}

$manifest = [ordered]@{
    version = $Version
    notes = $Notes
    pub_date = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")
    platforms = $platforms
}
$outPath = if ([System.IO.Path]::IsPathRooted($Out)) { $Out } else { Join-Path $root $Out }
$json = $manifest | ConvertTo-Json -Depth 6
[System.IO.File]::WriteAllText($outPath, $json + "`n", (New-Object System.Text.UTF8Encoding($false)))
Write-Host "已生成发布清单：$outPath"
Write-Host "请核对 URL 后，将 latest.json 与该安装包及其 .sig 一并上传到 GitHub Releases。"
exit 0

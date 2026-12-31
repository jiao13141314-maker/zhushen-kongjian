# Build the local Windows web game into a new folder. No game is launched.
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)][string] $OutDir
)
$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$dest = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutDir)
if (Test-Path -LiteralPath $dest) { throw "Select a new output folder: $dest" }
$web = Join-Path $repo 'apps\web'
$ui = Join-Path $repo 'apps\desktop'
$cli = Join-Path $repo 'tools\playthrough\Cargo.toml'
$assets = @('open.mjs','server.mjs','party_setup.mjs','启动本地试玩.cmd','启动Sol角色版.cmd')
$prevEdition=$env:VITE_MGS_EDITION
$env:VITE_MGS_EDITION='11'
foreach ($asset in $assets) {
    if (-not (Test-Path -LiteralPath (Join-Path $web $asset) -PathType Leaf)) { throw "Missing $asset" }
}
$target = $env:CARGO_TARGET_DIR
if (-not $target) { $target = Join-Path $repo 'target' }
$target = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($target)
function Invoke-TrialCommand {
    param([string]$Program,[string[]]$Arguments)
    & $Program @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$Program failed ($LASTEXITCODE)" }
}
Push-Location -LiteralPath $ui
try {
    Invoke-TrialCommand 'node' @('node_modules/typescript/bin/tsc','--noEmit')
    Invoke-TrialCommand 'cargo' @('build','--offline','--locked','--release','--manifest-path',$cli,'--target-dir',$target,'--bin','web_session')
    New-Item -ItemType Directory -Path $dest -ErrorAction Stop | Out-Null
    $options = @((Join-Path $PSScriptRoot 'stage-season11.mjs'),'--out',(Join-Path $dest 'data'),'--web-budget')
    Invoke-TrialCommand 'node' $options
    Copy-Item -LiteralPath (Join-Path $repo 'data\roster_templates.json') -Destination (Join-Path $dest 'data\roster_templates.json')
    Invoke-TrialCommand 'node' @('node_modules/vite/bin/vite.js','build','--outDir',(Join-Path $dest 'dist'))
    foreach ($asset in $assets) {
        if ($asset.EndsWith('.cmd')) {
            $body = [IO.File]::ReadAllText((Join-Path $web $asset)).Replace('06.1','11').Replace("`r`n","`n").Replace("`n","`r`n")
            [IO.File]::WriteAllText((Join-Path $dest $asset),$body,[Text.Encoding]::ASCII)
        } else {
            Copy-Item -LiteralPath (Join-Path $web $asset) -Destination $dest
        }
    }
    Copy-Item -LiteralPath (Join-Path $target 'release\web_session.exe') -Destination $dest
    $manifest = [ordered]@{edition='11';world='长夜有崖';revision='cliff'}
    [IO.File]::WriteAllText((Join-Path $dest 'cliff11.json'),($manifest|ConvertTo-Json -Compress),[Text.UTF8Encoding]::new($false))
    $guide=Join-Path $PSScriptRoot 'season11/试玩说明.txt'
    Copy-Item -LiteralPath $guide -Destination (Join-Path $dest '试玩说明.txt')
    Write-Output "Built $dest"
} finally { $env:VITE_MGS_EDITION=$prevEdition; Pop-Location }

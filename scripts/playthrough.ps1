param(
  [ValidateSet("W01", "W02")][string]$World = "W01",
  [ValidateSet("W01", "W02")][string]$NextWorld = "W02",
  [int]$Seed = 5,
  [string]$SaveDir = ""
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$args = @("--world", $World, "--next-world", $NextWorld, "--seed", "$Seed")
if ($SaveDir) { $args += @("--save-dir", $SaveDir) }

Push-Location $root
try {
  & cargo run --offline --manifest-path tools/playthrough/Cargo.toml -- @args
  if ($LASTEXITCODE -ne 0) { throw "模拟游玩剧本失败（退出码 $LASTEXITCODE）" }
} finally {
  Pop-Location
}

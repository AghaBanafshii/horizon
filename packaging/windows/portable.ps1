param([Parameter(ValueFromRemainingArguments = $true)][string[]] $LauncherArgs)
$ErrorActionPreference = "Stop"
$root = [System.IO.Path]::GetFullPath($PSScriptRoot)
$exe = Join-Path $root "horizon-launcher.exe"
if (-not (Test-Path -LiteralPath $exe -PathType Leaf)) { Write-Error "horizon-launcher.exe is missing."; exit 1 }
$data = Join-Path $root "portable-data"
$launcherData = Join-Path $data "launcher"
$gameData = Join-Path $data "game"
$buildData = Join-Path $data "build"
foreach ($folder in @($data, $launcherData, $gameData, $buildData)) { New-Item -ItemType Directory -Force -Path $folder | Out-Null }
# Refresh absolute roots every launch so moving the whole folder to another drive remains safe.
$locationFile = Join-Path $data "location.json"
$location = @{ version = 1; roots = @{ launcher = [System.IO.Path]::GetFullPath($launcherData); game = [System.IO.Path]::GetFullPath($gameData); build = [System.IO.Path]::GetFullPath($buildData) } }
$json = $location | ConvertTo-Json -Depth 5
[System.IO.File]::WriteAllText($locationFile, $json, [System.Text.UTF8Encoding]::new($false))
$env:HORIZON_LAUNCHER_LOCATION_FILE = $locationFile
$env:HORIZON_PORTABLE = "1"
& $exe @LauncherArgs
exit $LASTEXITCODE
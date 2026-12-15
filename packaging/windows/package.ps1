<#
.SYNOPSIS
    Builds the portable Windows x64 release package and SHA256SUMS.txt in dist\.
#>
[CmdletBinding()]
param(
    [string]$Version = ""
)

$ErrorActionPreference = "Stop"
$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path

if (-not $Version) {
    $CargoToml = Get-Content (Join-Path $RepoRoot "Cargo.toml") -Raw
    if ($CargoToml -match '(?m)^version\s*=\s*"([^"]+)"') {
        $Version = $Matches[1]
    } else {
        $Version = "0.1.0"
    }
}
$Version = $Version -replace '^v', ''

$ReleaseDir = Join-Path $RepoRoot "target\release"
$ExePath = Join-Path $ReleaseDir "veloce.exe"
$DllPath = Join-Path $ReleaseDir "WebView2Loader.dll"

if (-not (Test-Path $ExePath)) { throw "Missing $ExePath. Run cargo build --release first." }
if (-not (Test-Path $DllPath)) { throw "Missing $DllPath. Ensure build.rs copied WebView2Loader.dll." }

$DistDir = Join-Path $RepoRoot "dist"
$StageName = "Veloce-v$Version-windows-x86_64-portable"
$StageDir = Join-Path $DistDir $StageName
$ZipPath = Join-Path $DistDir "$StageName.zip"
$SumsPath = Join-Path $DistDir "SHA256SUMS.txt"

if (Test-Path $StageDir) { Remove-Item -Path $StageDir -Recurse -Force }
if (Test-Path $ZipPath) { Remove-Item -Path $ZipPath -Force }
New-Item -ItemType Directory -Path $StageDir -Force | Out-Null

Copy-Item $ExePath (Join-Path $StageDir "veloce.exe") -Force
Copy-Item $DllPath (Join-Path $StageDir "WebView2Loader.dll") -Force
Copy-Item (Join-Path $RepoRoot "assets\veloce.ico") (Join-Path $StageDir "veloce.ico") -Force
Copy-Item (Join-Path $RepoRoot "LICENSE") (Join-Path $StageDir "LICENSE") -Force
Copy-Item (Join-Path $RepoRoot "README.md") (Join-Path $StageDir "README.md") -Force
Copy-Item (Join-Path $RepoRoot "SECURITY.md") (Join-Path $StageDir "SECURITY.md") -Force
Copy-Item (Join-Path $RepoRoot "CHANGELOG.md") (Join-Path $StageDir "CHANGELOG.md") -Force
Copy-Item (Join-Path $RepoRoot "packaging\windows\install.ps1") (Join-Path $StageDir "install.ps1") -Force
Copy-Item (Join-Path $RepoRoot "packaging\windows\uninstall.ps1") (Join-Path $StageDir "uninstall.ps1") -Force

Compress-Archive -Path (Join-Path $StageDir "*") -DestinationPath $ZipPath -CompressionLevel Optimal
Copy-Item (Join-Path $RepoRoot "packaging\windows\install.ps1") (Join-Path $DistDir "install.ps1") -Force

$ZipHash = (Get-FileHash -Path $ZipPath -Algorithm SHA256).Hash.ToLowerInvariant()
$ExeHash = (Get-FileHash -Path $ExePath -Algorithm SHA256).Hash.ToLowerInvariant()
$InstHash = (Get-FileHash -Path (Join-Path $DistDir "install.ps1") -Algorithm SHA256).Hash.ToLowerInvariant()

@(
    "$ZipHash  $StageName.zip"
    "$ExeHash  veloce.exe"
    "$InstHash  install.ps1"
) | Set-Content -Path $SumsPath -Encoding UTF8

Remove-Item -Path $StageDir -Recurse -Force

Write-Host "[Veloce] Packaged: $ZipPath" -ForegroundColor Green
Write-Host "[Veloce] Checksums: $SumsPath" -ForegroundColor Green
Get-Content $SumsPath

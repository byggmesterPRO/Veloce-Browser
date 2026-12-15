$ErrorActionPreference = "Stop"

# Use local MSYS2 + nightly GNU toolchain if Windows SDK is missing for MSVC
$hasWinSdk = Test-Path "C:\Program Files (x86)\Windows Kits\10\Lib"
$gnuBin = "C:\msys64\ucrt64\bin"
$selfContained = "$env:USERPROFILE\.rustup\toolchains\nightly-2026-12-06-x86_64-pc-windows-gnu\lib\rustlib\x86_64-pc-windows-gnu\bin\self-contained"

if (-not $hasWinSdk -and (Test-Path $gnuBin) -and (Test-Path $selfContained)) {
    $env:PATH = "$gnuBin;$selfContained;$env:PATH"
}

cargo build --release
Write-Host "Built: $PSScriptRoot\target\release\veloce.exe"

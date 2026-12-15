<#
.SYNOPSIS
    Uninstalls Veloce Browser for the current Windows user.
#>
[CmdletBinding()]
param(
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA "Veloce"),
    [switch]$PurgeData
)

$ErrorActionPreference = "SilentlyContinue"
$RegKey = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\VeloceBrowser"

Write-Host "[Veloce] Closing any running Veloce processes..." -ForegroundColor Cyan
Get-Process -Name "veloce" -ErrorAction SilentlyContinue | ForEach-Object {
    $_.CloseMainWindow() | Out-Null
    if (-not $_.WaitForExit(3000)) { $_.Kill() }
}

$Shortcuts = @(
    (Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\Veloce.lnk"),
    (Join-Path ([Environment]::GetFolderPath("Desktop")) "Veloce.lnk")
)
foreach ($s in $Shortcuts) {
    if (Test-Path $s) { Remove-Item -Path $s -Force }
}

if (Test-Path $RegKey) {
    Remove-Item -Path $RegKey -Recurse -Force
}

if (Test-Path $InstallDir) {
    # Schedule self-deletion after PowerShell exits cleanly if running from inside $InstallDir
    Start-Process -WindowStyle Hidden -FilePath "cmd.exe" -ArgumentList "/c ping 127.0.0.1 -n 2 >nul & rmdir /s /q `"$InstallDir`""
}

if ($PurgeData) {
    $AppDataVeloce = Join-Path $env:APPDATA "Veloce"
    $LocalVeloce = Join-Path $env:LOCALAPPDATA "Veloce"
    foreach ($d in @($AppDataVeloce, $LocalVeloce)) {
        if (Test-Path $d) { Remove-Item -Path $d -Recurse -Force }
    }
    Write-Host "[Veloce] Removed user configuration and WebView2 profiles." -ForegroundColor Yellow
}

Write-Host "[Veloce] Veloce Browser has been uninstalled." -ForegroundColor Green

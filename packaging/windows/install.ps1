<#
.SYNOPSIS
    Installs Veloce Browser for the current Windows user (%LOCALAPPDATA%\Veloce).
.DESCRIPTION
    Supports both offline installation (from an extracted release ZIP) and remote
    one-line installation via GitHub Releases with SHA-256 checksum verification.
#>
[CmdletBinding()]
param(
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA "Veloce"),
    [switch]$NoDesktopShortcut,
    [switch]$Launch
)

$ErrorActionPreference = "Stop"
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$Repo = "dankakshat/Veloce-Broswer"
$RegKey = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\VeloceBrowser"

function Write-Info([string]$Msg) { Write-Host "[Veloce] $Msg" -ForegroundColor Cyan }
function Write-Ok([string]$Msg)   { Write-Host "[Veloce] $Msg" -ForegroundColor Green }
function Write-Warn([string]$Msg) { Write-Host "[Veloce] $Msg" -ForegroundColor Yellow }

function Test-WebView2Runtime {
    $guid = "{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"
    $paths = @(
        "HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\$guid",
        "HKLM:\SOFTWARE\Microsoft\EdgeUpdate\Clients\$guid",
        "HKCU:\Software\Microsoft\EdgeUpdate\Clients\$guid"
    )
    foreach ($p in $paths) {
        if (Test-Path $p) {
            $ver = (Get-ItemProperty -Path $p -ErrorAction SilentlyContinue).pv
            if ($ver) { return $ver }
        }
    }
    return $null
}

$ScriptRoot = if ($PSScriptRoot) { $PSScriptRoot } else { (Get-Location).Path }
$LocalExe = Join-Path $ScriptRoot "veloce.exe"
$LocalDll = Join-Path $ScriptRoot "WebView2Loader.dll"
$TempStage = $null
$Version = "0.1.0"

try {
    $SourceDir = $null

    if ((Test-Path $LocalExe) -and (Test-Path $LocalDll)) {
        Write-Info "Installing from local extracted bundle: $ScriptRoot"
        $SourceDir = $ScriptRoot
    } else {
        Write-Info "Fetching latest Veloce release metadata from GitHub ($Repo)..."
        $Headers = @{ "User-Agent" = "Veloce-Installer" }
        $Release = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest" -Headers $Headers
        $Version = ($Release.tag_name -replace '^v', '')

        $ZipAsset = $Release.assets | Where-Object { $_.name -like "*windows-x86_64-portable.zip" } | Select-Object -First 1
        if (-not $ZipAsset) {
            throw "Could not find Windows x64 portable ZIP asset in release $($Release.tag_name)."
        }

        $TempStage = Join-Path ([System.IO.Path]::GetTempPath()) ("veloce-install-" + [Guid]::NewGuid().ToString("N"))
        New-Item -ItemType Directory -Path $TempStage -Force | Out-Null

        $ZipPath = Join-Path $TempStage $ZipAsset.name
        Write-Info "Downloading $($ZipAsset.name)..."
        Invoke-WebRequest -Uri $ZipAsset.browser_download_url -OutFile $ZipPath -Headers $Headers

        $SumAsset = $Release.assets | Where-Object { $_.name -eq "SHA256SUMS.txt" } | Select-Object -First 1
        if ($SumAsset) {
            $SumPath = Join-Path $TempStage "SHA256SUMS.txt"
            Invoke-WebRequest -Uri $SumAsset.browser_download_url -OutFile $SumPath -Headers $Headers
            $ExpectedLine = Get-Content $SumPath | Where-Object { $_ -match [regex]::Escape($ZipAsset.name) } | Select-Object -First 1
            if ($ExpectedLine) {
                $ExpectedHash = ($ExpectedLine.Trim() -split '\s+')[0].ToUpperInvariant()
                $ActualHash = (Get-FileHash -Path $ZipPath -Algorithm SHA256).Hash.ToUpperInvariant()
                if ($ExpectedHash -ne $ActualHash) {
                    throw "SHA-256 verification failed! Expected $ExpectedHash, got $ActualHash."
                }
                Write-Ok "SHA-256 verified: $ActualHash"
            }
        } else {
            Write-Warn "SHA256SUMS.txt asset not found on release; proceeding carefully."
        }

        $ExtractDir = Join-Path $TempStage "extracted"
        Expand-Archive -Path $ZipPath -DestinationPath $ExtractDir -Force
        if (Test-Path (Join-Path $ExtractDir "veloce.exe")) {
            $SourceDir = $ExtractDir
        } else {
            $Nested = Get-ChildItem -Path $ExtractDir -Recurse -Filter "veloce.exe" | Select-Object -First 1
            if (-not $Nested) { throw "veloce.exe missing inside downloaded archive." }
            $SourceDir = $Nested.Directory.FullName
        }
    }

    # Stop any running Veloce instance cleanly before replacing files
    Get-Process -Name "veloce" -ErrorAction SilentlyContinue | ForEach-Object {
        Write-Info "Closing running Veloce process (PID $($_.Id))..."
        $_.CloseMainWindow() | Out-Null
        if (-not $_.WaitForExit(3000)) { $_.Kill() }
    }

    New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null

    foreach ($item in @("veloce.exe", "WebView2Loader.dll", "LICENSE", "README.md", "SECURITY.md", "uninstall.ps1")) {
        $cand = Join-Path $SourceDir $item
        if (Test-Path $cand) {
            Copy-Item -Path $cand -Destination (Join-Path $InstallDir $item) -Force
        }
    }

    # Resolve icon location (root or assets/)
    $IconSrc = @(
        (Join-Path $SourceDir "veloce.ico"),
        (Join-Path $SourceDir "assets\veloce.ico")
    ) | Where-Object { Test-Path $_ } | Select-Object -First 1
    $InstalledIcon = Join-Path $InstallDir "veloce.ico"
    if ($IconSrc) {
        Copy-Item -Path $IconSrc -Destination $InstalledIcon -Force
    }

    # Ensure uninstaller exists even if remote archive omitted it
    $UninstallDest = Join-Path $InstallDir "uninstall.ps1"
    if (-not (Test-Path $UninstallDest)) {
        $UninstallUrl = "https://raw.githubusercontent.com/$Repo/main/packaging/windows/uninstall.ps1"
        try { Invoke-WebRequest -Uri $UninstallUrl -OutFile $UninstallDest -UseBasicParsing } catch {}
    }

    # Create Start Menu & Desktop shortcuts
    $ExeDest = Join-Path $InstallDir "veloce.exe"
    $WshShell = New-Object -ComObject WScript.Shell
    $StartMenuDir = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs"
    $ShortcutTargets = @((Join-Path $StartMenuDir "Veloce.lnk"))
    if (-not $NoDesktopShortcut) {
        $DesktopDir = [Environment]::GetFolderPath("Desktop")
        $ShortcutTargets += (Join-Path $DesktopDir "Veloce.lnk")
    }
    foreach ($LnkPath in $ShortcutTargets) {
        $Sc = $WshShell.CreateShortcut($LnkPath)
        $Sc.TargetPath = $ExeDest
        $Sc.WorkingDirectory = $InstallDir
        $Sc.Description = "Veloce — Fast Pure-Rust Browser"
        if (Test-Path $InstalledIcon) { $Sc.IconLocation = "$InstalledIcon,0" } else { $Sc.IconLocation = "$ExeDest,0" }
        $Sc.Save()
    }

    # Register Windows Uninstall entry
    New-Item -Path $RegKey -Force | Out-Null
    Set-ItemProperty -Path $RegKey -Name "DisplayName" -Value "Veloce Browser"
    Set-ItemProperty -Path $RegKey -Name "DisplayVersion" -Value $Version
    Set-ItemProperty -Path $RegKey -Name "Publisher" -Value "dankakshat"
    Set-ItemProperty -Path $RegKey -Name "InstallLocation" -Value $InstallDir
    Set-ItemProperty -Path $RegKey -Name "DisplayIcon" -Value $(if (Test-Path $InstalledIcon) { $InstalledIcon } else { $ExeDest })
    Set-ItemProperty -Path $RegKey -Name "URLInfoAbout" -Value "https://github.com/$Repo"
    Set-ItemProperty -Path $RegKey -Name "NoModify" -Value 1 -Type DWord
    Set-ItemProperty -Path $RegKey -Name "NoRepair" -Value 1 -Type DWord
    Set-ItemProperty -Path $RegKey -Name "UninstallString" -Value "powershell.exe -NoProfile -ExecutionPolicy Bypass -File `"$UninstallDest`""

    $Wv2Ver = Test-WebView2Runtime
    if ($Wv2Ver) {
        Write-Ok "WebView2 Runtime detected ($Wv2Ver)."
    } else {
        Write-Warn "Microsoft Edge WebView2 Runtime was not detected. External sites require WebView2:"
        Write-Warn "  https://developer.microsoft.com/en-us/microsoft-edge/webview2/"
    }

    Write-Ok "Veloce v$Version installed to $InstallDir"
    Write-Ok "Shortcuts added to Start Menu$(if (-not $NoDesktopShortcut) { ' and Desktop' })."

    if ($Launch) {
        Start-Process -FilePath $ExeDest -WorkingDirectory $InstallDir
    }
}
finally {
    if ($TempStage -and (Test-Path $TempStage)) {
        Remove-Item -Path $TempStage -Recurse -Force -ErrorAction SilentlyContinue
    }
}

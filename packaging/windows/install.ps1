# .SYNOPSIS
#     Installs Veloce Browser for the current Windows user (%LOCALAPPDATA%\Veloce).
# .DESCRIPTION
#     Supports both offline installation (from an extracted release ZIP) and remote
#     one-line installation (`irm ... | iex`) via GitHub Releases with SHA-256 verification.
function Install-Veloce {
    [CmdletBinding()]
    param(
        [string]$InstallDir = (Join-Path $env:LOCALAPPDATA "Veloce"),
        [string]$ScriptRoot = "",
        [switch]$NoDesktopShortcut,
        [switch]$Launch
    )

    $ErrorActionPreference = "Stop"
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

    $Repo = "dankakshat/Veloce-Browser"
    $RegKey = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\VeloceBrowser"
    $DefaultTag = "v0.1.0"

    function Write-Info([string]$Msg) { Write-Host "[Veloce] $Msg" -ForegroundColor Cyan }
    function Write-Ok([string]$Msg)   { Write-Host "[Veloce] $Msg" -ForegroundColor Green }
    function Write-Warn([string]$Msg) { Write-Host "[Veloce] $Msg" -ForegroundColor Yellow }

    function Get-LatestReleaseTag {
        # Resolve https://github.com/<owner>/<repo>/releases/latest redirect first (no REST API rate limit)
        try {
            $req = [System.Net.HttpWebRequest]::Create("https://github.com/$Repo/releases/latest")
            $req.Method = "HEAD"
            $req.AllowAutoRedirect = $false
            $req.UserAgent = "Veloce-Installer"
            $resp = $req.GetResponse()
            $loc = $resp.Headers["Location"]
            $resp.Close()
            if ($loc -and ($loc -match '/releases/tag/([^/?#]+)')) {
                return $Matches[1]
            }
        } catch {
            # Some .NET builds treat 302 with AllowAutoRedirect=$false cleanly; ignore and try GET/API fallback
        }
        try {
            $r = Invoke-WebRequest -Uri "https://github.com/$Repo/releases/latest" -UseBasicParsing -Headers @{ "User-Agent" = "Veloce-Installer" }
            if ($r.BaseResponse -and $r.BaseResponse.ResponseUri -and ($r.BaseResponse.ResponseUri.AbsolutePath -match '/releases/tag/([^/?#]+)')) {
                return $Matches[1]
            }
        } catch {}
        try {
            $rel = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest" -Headers @{ "User-Agent" = "Veloce-Installer" }
            if ($rel.tag_name) { return [string]$rel.tag_name }
        } catch {}
        return $DefaultTag
    }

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

    $LocalExe = if ($ScriptRoot) { Join-Path $ScriptRoot "veloce.exe" } else { "" }
    $LocalDll = if ($ScriptRoot) { Join-Path $ScriptRoot "WebView2Loader.dll" } else { "" }
    $TempStage = $null
    $Version = $DefaultTag -replace '^v', ''

    try {
        $SourceDir = $null

        if ($ScriptRoot -and (Test-Path $LocalExe) -and (Test-Path $LocalDll)) {
            Write-Info "Installing from local extracted bundle: $ScriptRoot"
            $SourceDir = $ScriptRoot
        } else {
            Write-Info "Resolving latest Veloce release ($Repo)..."
            $Tag = Get-LatestReleaseTag
            $Version = $Tag -replace '^v', ''
            $ZipName = "Veloce-$Tag-windows-x86_64-portable.zip"
            $ZipUrl = "https://github.com/$Repo/releases/download/$Tag/$ZipName"
            $SumUrl = "https://github.com/$Repo/releases/download/$Tag/SHA256SUMS.txt"
            $Headers = @{ "User-Agent" = "Veloce-Installer" }

            $TempStage = Join-Path ([System.IO.Path]::GetTempPath()) ("veloce-install-" + [Guid]::NewGuid().ToString("N"))
            New-Item -ItemType Directory -Path $TempStage -Force | Out-Null

            $ZipPath = Join-Path $TempStage $ZipName
            Write-Info "Downloading $ZipName ($Tag)..."
            Invoke-WebRequest -Uri $ZipUrl -OutFile $ZipPath -UseBasicParsing -Headers $Headers

            $SumPath = Join-Path $TempStage "SHA256SUMS.txt"
            $SumOk = $false
            try {
                Invoke-WebRequest -Uri $SumUrl -OutFile $SumPath -UseBasicParsing -Headers $Headers
                $SumOk = Test-Path $SumPath
            } catch {}

            if ($SumOk) {
                $ExpectedLine = Get-Content $SumPath | Where-Object { $_ -match [regex]::Escape($ZipName) } | Select-Object -First 1
                if ($ExpectedLine) {
                    $ExpectedHash = ($ExpectedLine.Trim() -split '\s+')[0].ToUpperInvariant()
                    $ActualHash = (Get-FileHash -Path $ZipPath -Algorithm SHA256).Hash.ToUpperInvariant()
                    if ($ExpectedHash -ne $ActualHash) {
                        throw "SHA-256 verification failed! Expected $ExpectedHash, got $ActualHash."
                    }
                    Write-Ok "SHA-256 verified: $ActualHash"
                }
            } else {
                Write-Warn "SHA256SUMS.txt could not be fetched; skipped hash check."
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

        foreach ($item in @("veloce.exe", "WebView2Loader.dll", "LICENSE", "README.md", "SECURITY.md", "CHANGELOG.md", "uninstall.ps1")) {
            $cand = Join-Path $SourceDir $item
            if (Test-Path $cand) {
                Copy-Item -Path $cand -Destination (Join-Path $InstallDir $item) -Force
            }
        }

        $IconSrc = @(
            (Join-Path $SourceDir "veloce.ico"),
            (Join-Path $SourceDir "assets\veloce.ico")
        ) | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
        $InstalledIcon = Join-Path $InstallDir "veloce.ico"
        if ($IconSrc) {
            Copy-Item -Path $IconSrc -Destination $InstalledIcon -Force
        }

        $UninstallDest = Join-Path $InstallDir "uninstall.ps1"
        if (-not (Test-Path $UninstallDest)) {
            $UninstallUrl = "https://raw.githubusercontent.com/$Repo/main/packaging/windows/uninstall.ps1"
            try { Invoke-WebRequest -Uri $UninstallUrl -OutFile $UninstallDest -UseBasicParsing } catch {}
        }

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
            $Sc.Description = "Veloce - Fast Pure-Rust Browser"
            if (Test-Path $InstalledIcon) { $Sc.IconLocation = "$InstalledIcon,0" } else { $Sc.IconLocation = "$ExeDest,0" }
            $Sc.Save()
        }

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
}

$CallParams = @{}
if ($PSScriptRoot) { $CallParams["ScriptRoot"] = $PSScriptRoot }
if ($env:VELOCE_INSTALL_DIR) { $CallParams["InstallDir"] = $env:VELOCE_INSTALL_DIR }

for ($i = 0; $i -lt $args.Count; $i++) {
    $a = [string]$args[$i]
    if ($a -ieq "-InstallDir" -and ($i + 1) -lt $args.Count) {
        $CallParams["InstallDir"] = [string]$args[++$i]
    } elseif ($a -ieq "-NoDesktopShortcut") {
        $CallParams["NoDesktopShortcut"] = $true
    } elseif ($a -ieq "-Launch") {
        $CallParams["Launch"] = $true
    }
}

Install-Veloce @CallParams

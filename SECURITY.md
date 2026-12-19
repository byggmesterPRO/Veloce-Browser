# Security Policy

## Supported Versions

Only the latest release receives active security patches and dependency updates.

| Version | Supported |
| ------- | --------- |
| `0.1.x` | :white_check_mark: Yes |
| `< 0.1.0` | :x: No |

---

## Reporting a Vulnerability

**Please do not open public GitHub Issues for unpatched security vulnerabilities.**

Instead, report vulnerabilities privately through GitHub Security Advisories:

- **Private Advisory**: [https://github.com/dankakshat/Veloce-Browser/security/advisories/new](https://github.com/dankakshat/Veloce-Browser/security/advisories/new)
- **Maintainer Contact**: `akshatorignal@gmail.com` (include `[VELOCE SECURITY]` in the subject)

Please include:
1. A concise description of the issue and affected module (e.g., `webview_mgr`, `adblock_engine`, `icon_manager`, URI navigation, or workspace isolation).
2. Minimal reproduction steps or proof-of-concept.
3. Impact assessment (arbitrary code execution, cross-workspace leak, privilege escalation, UI spoofing).

You can expect an acknowledgment within **72 hours** and a remediation timeline once reproduced.

---

## Security Architecture & Threat Model

Veloce separates the trusted browser chrome from untrusted web content across OS process boundaries:

### 1. Memory Safety & Process Isolation
- **Browser UI, State, Configuration & Adblock Engine (`veloce.exe`)**: Written in Rust. Only explicitly bounded Win32/COM FFI calls live inside `webview_mgr.rs`, `icon_manager.rs`, and DWM window setup in `main.rs`.
- **Untrusted Web Content**: Executed inside Windows WebView2's sandboxed multi-process renderer (`msedgewebview2.exe`), inheriting OS-level site isolation, JIT hardening, and Chromium security updates without bloating Veloce's binary.

### 2. Workspace Profile Isolation
- Each Veloce Workspace maps to a separate WebView2 `ProfileName` directory under `%LOCALAPPDATA%\Veloce\webviews`, isolating cookies, `localStorage`, IndexedDB, cache, and login sessions across Workspaces.

### 3. Network & Tracking Protection
- **Rust Ad/Tracker Engine (`adblock-rust`)**: Filters subresource requests inside `WebResourceRequested` before network dispatch when enabled.
- **Query Parameter Sanitizer**: Automatically strips common tracking query parameters (`utm_*`, `fbclid`, `gclid`, `mc_*`, etc.) prior to navigation when enabled.

### 4. Zero Telemetry Guarantee
- Veloce collects **no analytics, crash telemetry, usage beacons, or auto-updater pings**. All settings live locally in `%APPDATA%\Veloce\config.toml`.

### 5. Supply-Chain & Release Verification
- Every release artifact publishes `SHA256SUMS.txt` generated directly in CI.
- Automated dependency monitoring runs via `.github/dependabot.yml` and `cargo audit` checks in CI.

Verify downloaded Windows releases before running:

```powershell
Get-FileHash .\Veloce-v0.1.0-windows-x86_64-portable.zip -Algorithm SHA256
```

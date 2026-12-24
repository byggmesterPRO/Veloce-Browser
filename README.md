<div align="center">

<img src="assets/banner.svg" alt="Veloce Browser Banner" width="100%" />

<br/>

[![Release](https://img.shields.io/github/v/release/dankakshat/Veloce-Browser?include_prereleases&style=for-the-badge&color=5EEAD4&labelColor=11152A)](https://github.com/dankakshat/Veloce-Browser/releases)
[![CI](https://img.shields.io/github/actions/workflow/status/dankakshat/Veloce-Browser/ci.yml?branch=main&style=for-the-badge&label=CI&labelColor=11152A)](https://github.com/dankakshat/Veloce-Browser/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-7C4DFF?style=for-the-badge&labelColor=11152A)](LICENSE)
[![Built With Rust](https://img.shields.io/badge/Built_With-Rust_2024-F97316?style=for-the-badge&logo=rust&logoColor=white&labelColor=11152A)](https://www.rust-lang.org/)
[![Platform: Windows x64](https://img.shields.io/badge/Windows-x64_Ready-0078D4?style=for-the-badge&logo=windows&logoColor=white&labelColor=11152A)](#windows-download--install)
[![Security Policy](https://img.shields.io/badge/Security-Policy-22C55E?style=for-the-badge&labelColor=11152A)](SECURITY.md)
[![Listed on Rustyard](https://rustyard.store/badge.svg)](https://rustyard.store/apps/veloce-browser/)

<h3>
Ultra-fast, low-RAM desktop browser built from scratch with a pure-Rust GPU shell &amp; OS-native web engine.
</h3>

<p>
No Electron. No bundled Chromium binary. Instant pure-Rust UI on startup, pure Black &amp; Grey default aesthetic, isolated Workspaces, 4-pane Split View, collapsible Sidebar Web Panels, Rust AdBlocker, and a live App Icon customizer.
</p>

[Screenshots](#screenshots) · [Download](#download--install) · [Features](#why-veloce) · [Customization Hub](#customization-hub-velocehub) · [Architecture](#architecture) · [Shortcuts](#keyboard-shortcuts) · [Security](SECURITY.md)

</div>

---

## Screenshots

<p align="center">
  <img src="assets/demo.gif" alt="Veloce Browser live theme and layout tour" width="100%" />
</p>

| Black & Grey · Vertical Tabs (`veloce://newtab`) | Tokyo Night · Multi-Row Tabs · Left Sidebar |
| :---: | :---: |
| <img src="assets/screenshots/01-newtab-black-grey.png" alt="Veloce Black & Grey theme with vertical tabs and notes sidebar" /> | <img src="assets/screenshots/04-tokyonight-multirow.png" alt="Veloce Tokyo Night theme with multi-row tabs and left sidebar" /> |
| **Catppuccin Mocha · Horizontal Tabs · Bottom Omnibar** | **Dawn Light · Collapsed Tab Rail (`veloce://hub`)** |
| <img src="assets/screenshots/03-catppuccin-horizontal.png" alt="Veloce Catppuccin Mocha theme with horizontal tabs and bottom omnibar" /> | <img src="assets/screenshots/05-dawn-light-rail.png" alt="Veloce Dawn Light theme with collapsed vertical tab rail" /> |

---

## Why Veloce?

Most "modern" desktop browsers ship an entire duplicate 250+ MB Chromium + JavaScript UI runtime before you even open your first tab. **Veloce** flips the stack:

1. **Pure-Rust UI Shell (`egui` + `glow` OpenGL)**: Every tab bar, workspace switcher, split pane chrome, sidebar drawer, bookmark manager, note pad, and customization panel is compiled to native machine code — no React/HTML browser chrome overhead.
2. **Lazy OS-Native Web Engine**: On startup (`veloce://newtab` / `veloce://hub`), Veloce runs purely in native Rust (**81.6 MB Private Bytes / 135.7 MB Working Set**, **0 `msedgewebview2.exe` processes**, **13.53 MiB** executable, **5.91 MiB** zipped). The WebView2 COM runtime only spins up when you navigate to an external `http(s)://` page or open a Web Panel.
3. **Power-User Productivity & Customization**: Built from scratch in Rust with **Vertical / Multi-Row / Horizontal Tabs**, **Top or Bottom Omnibar**, **Workspaces**, **Split View**, **Sidebar Web Panels + Notes**, and **live App Icon + Theme + User CSS customization**.

---

## Feature Highlights

| Category | What Veloce Ships Today (`v0.1.2`) |
| :--- | :--- |
| **Tab Layouts** | Switch live between **Vertical Tabs** (plus collapsible icon rail), **Horizontal Scrolling Tabs**, and **Multi-Row Wrapping Tabs**. |
| **Address Bar Position** | Flip the omnibar + navigation controls between **Top** and **Bottom** anytime from `veloce://hub`. |
| **Workspaces (Containers)** | Create color-coded Workspaces (`Personal`, `Work`, custom). Each maps to an isolated WebView2 `ProfileName` directory with separate cookies & login sessions. |
| **Split View (Up to 4 Panes)** | Tile 1 to 4 live tabs in one window: `Single`, `TwoVertical`, `TwoHorizontal`, `ThreeLeftMain`, or `FourGrid`. |
| **Dockable Sidebar** | Left or Right persistent icon rail with expandable **Bookmarks**, **History**, **Persistent Notes**, **Live Adblock Request Log**, and embedded **Web Panels**. |
| **Native Rust AdBlocker** | `adblock-rust` filters ads & trackers in `WebResourceRequested` before network dispatch, plus automatic URL tracking parameter stripping (`utm_*`, `fbclid`, `gclid`, etc.). |
| **Tab Hibernation** | Automatically suspends background tabs after an idle timeout (`TrySuspend`) or unloads controllers to free memory. |
| **Customization Hub (`veloce://hub`)** | 7 built-in themes + live custom palette editor, **live User CSS injection**, compact mode, corner radius slider, UI scaling (`0.85x–1.5x`), window title editor, and **Live App Icon Customizer**. |

---

## Customization Hub (`veloce://hub`)

Everything you expect from a deeply customizable browser is accessible inside **`veloce://hub`** (or press `Ctrl+Shift+H`):

- **Live App Icon Switcher**: Pick a built-in vector preset or load any custom `.png`, `.jpg`, `.webp`, or `.ico` image — updates the running window `HICON`, taskbar badge, New Tab emblem, exported `.ico`, and Desktop/Start Menu `.lnk` shortcuts immediately.
- **Themes & Colors**: Black & Grey (default), Stealth Dark, Midnight Glass, Catppuccin Mocha, Tokyo Night, Dawn Light, or Custom Colors + live accent overrides.
- **User CSS Engine**: Write custom CSS once inside the Hub and inject it live across loaded pages without restarting.

---

## Download & Install

### Platform Support Status

| Platform | Architecture | Status | Engine Backend | Package Format |
| :--- | :--- | :--- | :--- | :--- |
| **Windows 10 / 11** | `x86_64` | ✅ **Available (`v0.1.2`)** | WebView2 (`ICoreWebView2`) | Portable `.zip` & PowerShell Installer |
| **macOS 13+** | Apple Silicon / Intel | 🚧 **Planned (`v0.2.0`)** | `WKWebView` (planned) | Universal `.dmg` / Homebrew *(tracking below)* |
| **Linux** | `x86_64` | 🚧 **Planned (`v0.2.0`)** | `WebKitGTK` (planned) | `.AppImage` / `.deb` / Cargo *(Wine guide below)* |

---

### Windows (Download & Install)

**Prerequisites**: Windows 10 or Windows 11 (`x86_64`). Microsoft Edge WebView2 Runtime is already built into Windows 10/11 (if removed, grab the [Evergreen Bootstrapper](https://developer.microsoft.com/en-us/microsoft-edge/webview2/)).

#### Option 1: One-Line Installer (Recommended)
Installs `veloce.exe` + `WebView2Loader.dll` into `%LOCALAPPDATA%\Veloce`, verifies the download, adds Start Menu & Desktop shortcuts, and registers **Veloce** in Windows Installed Apps for clean uninstallation:

```powershell
irm https://raw.githubusercontent.com/dankakshat/Veloce-Browser/main/packaging/windows/install.ps1 | iex
```

#### Option 2: Portable ZIP Release
1. Download **`Veloce-v0.1.2-windows-x86_64-portable.zip`** and **`SHA256SUMS.txt`** from the [GitHub Releases page](https://github.com/dankakshat/Veloce-Browser/releases/latest).
2. Verify the archive checksum in PowerShell:
   ```powershell
   Get-FileHash .\Veloce-v0.1.2-windows-x86_64-portable.zip -Algorithm SHA256
   ```
3. Extract the folder and run **`veloce.exe`** directly (keep `WebView2Loader.dll` next to `veloce.exe`).
4. *(Optional)* Run `powershell -ExecutionPolicy Bypass -File .\install.ps1` inside the extracted folder to create shortcuts & Windows Add/Remove Programs registration, or `powershell -ExecutionPolicy Bypass -File .\uninstall.ps1` to remove it cleanly.

#### Option 3: Build from Source (Windows)
```powershell
git clone https://github.com/dankakshat/Veloce-Browser.git
cd Veloce-Browser
cargo test
cargo build --release
.\target\release\veloce.exe
```
*(Requires Rust `1.85+` with Visual Studio Build Tools + Windows SDK on standard MSVC setups, or MSYS2 `ucrt64` binutils + `x86_64-pc-windows-gnu` via `.\build.ps1`.)*

---

### macOS (Download & Porting Instructions)

> [!NOTE]
> **Status (`v0.1.2`)**: Native macOS builds are **not yet released** because Veloce `v0.1.2` directly binds Windows WebView2 COM (`webview2-com`) and Win32 DWM/`HICON` APIs.

**Roadmap for `v0.2.0` (`WKWebView` + `.app`/`.dmg`):**
- Native `WKWebView` backend with isolated `WKWebsiteDataStore` Workspaces and `WKContentRuleList` content blocking.
- Native `.icns` icon bundle generator for custom app icons.
- Once `v0.2.0` ships, installation will be available via GitHub Releases (`Veloce-universal-macos.dmg`) and Homebrew Cask.

**Tracking & Contributing on macOS:**
If you are a macOS Rust developer interested in building the `WKWebView` backend adapter, see [CONTRIBUTING.md](CONTRIBUTING.md) or open an issue on [GitHub Issues](https://github.com/dankakshat/Veloce-Browser/issues). Meanwhile, macOS users can test the Windows `v0.1.2` build inside a Windows 11 ARM/x64 VM (Parallels / VMware Fusion / UTM).

---

### Linux (Download & Running Instructions)

> [!NOTE]
> **Status (`v0.1.2`)**: Native Linux builds (`WebKitGTK`) are **planned for `v0.2.0`** and are not yet compiled into `.AppImage`/`.deb` packages in `v0.1.2`.

**Planned Native Linux Dependencies (`v0.2.0`):**
```bash
# Ubuntu / Debian (upcoming WebKitGTK backend)
sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev libssl-dev

# Arch Linux (upcoming)
sudo pacman -S webkit2gtk-4.1 gtk3
```

**Testing `v0.1.2` on Linux via Wine (Experimental):**
You can test the Windows portable zip on Linux using a modern **Wine 9+** prefix with WebView2 Evergreen installed:
```bash
# 1. Download Veloce-v0.1.2-windows-x86_64-portable.zip from GitHub Releases
unzip Veloce-v0.1.2-windows-x86_64-portable.zip -d veloce-win64
cd veloce-win64

# 2. Ensure Microsoft Edge WebView2 Runtime is installed inside your Wine prefix, then launch:
wine veloce.exe
```
*(If Wine reports OpenGL context creation issues in your compositor, ensure `mesa` / 64-bit OpenGL libraries are available.)*

---

## Architecture

```text
+-----------------------------------------------------------------------+
|                       Veloce Pure-Rust Shell                          |
|   egui 0.38 + glow (OpenGL) • Custom Titlebar • Tab Bar • Sidebar     |
|   BrowserState • Config (TOML) • Theme Engine • Icon Manager (HICON)  |
+-----------------------------------+-----------------------------------+
                                    |  Bounds Sync / Events / IPC
                                    v
+-----------------------------------------------------------------------+
|                     WebViewManager & Security Layer                   |
|   • Lazy On-Demand Initialization (0 WebView RAM on New Tab / Hub)    |
|   • adblock-rust Request Filtering (WebResourceRequested)             |
|   • URL Tracking Param Stripper & Live User CSS Injection             |
|   • Isolated Workspace Profiles (%LOCALAPPDATA%\Veloce\webviews)      |
+-----------------------------------+-----------------------------------+
                                    |
          +-------------------------+-------------------------+
          v                         v                         v
+-------------------+     +-------------------+     +-------------------+
| Workspace: Main   |     | Workspace: Work   |     |   Sidebar Web     |
| Split Panes 1..4  |     | Isolated Cookies  |     |   Panel Drawer    |
|  (WebView2 HW)    |     |  (TrySuspend)     |     |   (WebView2 HW)   |
+-------------------+     +-------------------+     +-------------------+
```

---

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl + T` | Open New Tab |
| `Ctrl + W` | Close Focused Tab |
| `Ctrl + L` | Focus Address / Search Bar |
| `Ctrl + R` / `F5` | Reload Focused Tab |
| `Ctrl + B` | Toggle Dockable Sidebar |
| `Ctrl + Shift + H` | Open Customization Hub (`veloce://hub`) |
| `F12` | Open WebView DevTools for Focused Tab |
| `Alt + Left` | Navigate Back |
| `Alt + Right` | Navigate Forward |

---

## Local Data Paths (Windows)

- **Configuration & Customization**: `%APPDATA%\Veloce\config.toml`
- **Exported Custom Icons**: `%APPDATA%\Veloce\icons\`
- **Workspace WebView2 Profiles**: `%LOCALAPPDATA%\Veloce\webviews\`

---

## Measured Footprint (`v0.1.1`, Windows 11 x64 Release Build)

Measured directly on the compiled release binary (`target\release\veloce.exe`):
- **Executable size**: `14,185,984 bytes` (`13.53 MiB`) + `WebView2Loader.dll`, **`5.91 MiB`** (`6,198,388 bytes`) compressed portable ZIP
- **Startup Idle Memory (`veloce://newtab`)**: **81.6 MB Private Bytes** / **135.7 MB Working Set** (**0** `msedgewebview2.exe` child processes spawned)
- **Honest note on loaded tabs**: WebView2 is Chromium under the hood — memory grows once you navigate to external `http(s)://` sites or open Web Panels.
- **Unit Test Suite (`cargo test`)**: 5/5 passing in `0.01s`

---

## Security & License

- Please review [SECURITY.md](SECURITY.md) for our vulnerability reporting workflow and sandbox/isolation guarantees.
- Released under the [MIT License](LICENSE).

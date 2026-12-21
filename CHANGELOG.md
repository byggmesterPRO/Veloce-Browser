# Changelog

All notable changes to **Veloce** are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Semantic Versioning](https://semver.org/).

## [0.1.2] - 2026-12-21

### Security & Fixed
- **Updated Repository References**: Replaced all stale `dankakshat/Veloce-Broswer` URLs with `dankakshat/Veloce-Browser` across `packaging/windows/install.ps1`, `Cargo.toml`, `README.md`, `CONTRIBUTING.md`, `SECURITY.md`, and `.github/ISSUE_TEMPLATE/config.yml`.
- **Removed Unverified Uninstaller Download**: `packaging/windows/install.ps1` now only registers `UninstallString` using the `uninstall.ps1` shipped inside the release bundle (no unverified fallback fetch from `raw.githubusercontent.com/.../main`), and bumped `$DefaultTag` to `v0.1.2`.

### Documentation
- Added real `assets/demo.gif`, 2×2 theme/layout screenshot gallery, and updated startup idle RAM metrics in `README.md`.

## [0.1.1] - 2026-12-15

### Fixed & Improved
- **Pure Black & Grey Default Aesthetic**: Switched default theme to `Black & Grey` (`ObsidianAmoled`), monochrome silver accent (`#D4D4DA`), neutral Workspace hues, and `ObsidianMono` icon (including clean automatic migration for untouched `0.1.0` default configs).
- **Vertical Tab Bar Virtualization & Close Button**: Switched vertical tabs to `ScrollArea::show_rows` with fixed row height (`32px`), ellipsized titles, non-overlapping click targets so the `X` close and hibernate buttons respond reliably every time, and debounced OS key-repeat on `Ctrl+T` / `Ctrl+W`.
- **Optimized Search & Address Bars**: Vertically centered and auto-width-fitted the top omnibar and New Tab search bar, added auto-select-all on focus, added clickable submit buttons, and aligned sidebar rail controls without edge clipping.
- **Windows One-Line Installer**: Fixed `irm ... | iex` compatibility for Windows PowerShell 5.1 (removed UTF-8 BOM and top-level `CmdletBinding`/`param`) with rate-limit-free release lookup.

## [0.1.0] - 2026-12-15

### Added
- **Pure-Rust GPU Shell**: `eframe` / `egui` UI powered by the lightweight `glow` OpenGL renderer with lazy on-demand WebView2 initialization.
- **Customizable Layout Engine**:
  - Vertical tabs (with collapsible icon rail), Horizontal scrolling tabs, and Multi-row wrapping tabs.
  - Toggleable Top or Bottom address/navigation bar, compact mode, frameless Win32 DWM rounded window chrome, and adjustable UI scaling (`0.85x–1.5x`).
- **Workspaces**: Isolated WebView2 `ProfileName` containers for separate cookies, storage, and logins per Workspace.
- **Split View**: Side-by-side browsing inside one window (`Single`, `TwoVertical`, `TwoHorizontal`, `ThreeLeftMain`, `FourGrid`).
- **Dockable Sidebar & Web Panels**: Left/Right collapsible icon rail with Bookmarks, History, persistent Veloce Notes, live Adblocker request log, and embedded WebView2 Web Panels.
- **Built-in Rust Adblocker & Tab Hibernation**: `adblock-rust` network request blocking, tracking parameter stripping, and automatic tab suspension/unload.
- **Customization Hub (`veloce://hub`) & Live App Icon Customizer**: Real-time theme presets, custom colors, live injected User CSS, custom window title, live Win32 `HICON` / taskbar icon switcher, custom image import, `.ico` export, and Desktop/Start Menu shortcut integration.
- **Packaging & Release Automation**: Portable Windows ZIP bundle, PowerShell installer/uninstaller (`install.ps1` / `uninstall.ps1`) with Add/Remove Programs registration, `SHA256SUMS.txt`, and GitHub Actions CI + Release pipelines.

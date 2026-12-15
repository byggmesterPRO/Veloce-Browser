# Changelog

All notable changes to **Veloce** are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Semantic Versioning](https://semver.org/).

## [0.1.0] - 2026-12-15

### Added
- **Pure-Rust GPU Shell**: `eframe` / `egui` UI powered by the lightweight `glow` OpenGL renderer with lazy on-demand WebView2 initialization.
- **Floorp-Inspired Layout Engine**:
  - Vertical tabs (with collapsible icon rail), Horizontal scrolling tabs, and Multi-row wrapping tabs.
  - Toggleable Top or Bottom address/navigation bar, compact mode, frameless Win32 DWM rounded window chrome, and adjustable UI scaling (`0.85x–1.5x`).
- **Workspaces**: Isolated WebView2 `ProfileName` containers for separate cookies, storage, and logins per Workspace.
- **Split View**: Side-by-side browsing inside one window (`Single`, `TwoVertical`, `TwoHorizontal`, `ThreeLeftMain`, `FourGrid`).
- **Dockable Sidebar & Web Panels**: Left/Right collapsible icon rail with Bookmarks, History, persistent Floorp-style Notes, live Adblocker request log, and embedded WebView2 Web Panels.
- **Built-in Rust Adblocker & Tab Hibernation**: `adblock-rust` network request blocking, tracking parameter stripping, and automatic tab suspension/unload.
- **Customization Hub (`veloce://hub`) & Live App Icon Customizer**: Real-time theme presets, custom colors, live injected User CSS, custom window title, live Win32 `HICON` / taskbar icon switcher, custom image import, `.ico` export, and Desktop/Start Menu shortcut integration.
- **Packaging & Release Automation**: Portable Windows ZIP bundle, PowerShell installer/uninstaller (`install.ps1` / `uninstall.ps1`) with Add/Remove Programs registration, `SHA256SUMS.txt`, and GitHub Actions CI + Release pipelines.

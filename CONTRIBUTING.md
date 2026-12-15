# Contributing to Veloce

Thank you for helping make **Veloce** faster, leaner, and more customizable!

## Getting Started

1. Fork [dankakshat/Veloce-Broswer](https://github.com/dankakshat/Veloce-Broswer) and clone your fork:
   ```bash
   git clone https://github.com/dankakshat/Veloce-Broswer.git
   cd Veloce-Broswer
   ```
2. Install Rust `1.85+` (edition 2024) via [rustup](https://rustup.rs/).
3. On Windows: ensure Microsoft Edge WebView2 Runtime is installed (preinstalled on Windows 10/11).
4. Run checks and tests before opening a PR:
   ```bash
   cargo test
   cargo clippy --all-targets -- -D warnings
   cargo build --release
   ```

## High-Impact Areas Open for Contributors

- **Cross-Platform Web Engine Backends (`v0.2.0`)**: Abstracting `WebViewManager` behind a platform trait to support **macOS (`WKWebView`)** and **Linux (`WebKitGTK`)**, plus `AppIconChoice` `.icns` / `.desktop` integration.
- **Accessibility & Keyboard Power-User Flow**: Tab cycling (`Ctrl+Tab`), quick command palette (`Ctrl+K`), find-in-page (`Ctrl+F`), and downloads manager.
- **Adblock List Updater**: Optional periodic Easylist/uBlock filter cache refresh inside `%LOCALAPPDATA%\Veloce`.

## Pull Request Guidelines

- Keep `cargo test` passing and add unit tests for pure-Rust state/adblock/config changes.
- Avoid `unsafe` blocks outside OS FFI boundaries (`webview_mgr.rs`, `icon_manager.rs`, `main.rs`) and document safety invariants clearly.
- Keep binary size and idle RAM overhead minimal — avoid pulling heavy runtime dependencies when Rust std or existing workspace crates suffice.

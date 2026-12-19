"""Capture real Veloce Browser screenshots, animated demo GIF, and idle RAM metrics.

Note: On Windows, Rust's `dirs::config_dir()` uses SHGetKnownFolderPath (ignores
the APPDATA env var), so this script safely backs up your exact original
%APPDATA%/Veloce/config.toml bytes, writes each showcase scene temporarily,
captures the newly launched window (brought to topmost), and always restores
your exact original config.toml in a finally block.

Usage:
    python tools/capture_showcase.py
"""

from __future__ import annotations

import ctypes
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

from PIL import Image, ImageGrab

try:
    import win32con
    import win32gui
    import win32process
    import win32ui
except ImportError:
    print("ERROR: pywin32 is required. Install with: pip install pywin32 pillow")
    sys.exit(1)

try:
    ctypes.windll.shcore.SetProcessDpiAwareness(2)
except Exception:
    try:
        ctypes.windll.user32.SetProcessDPIAware()
    except Exception:
        pass

REPO_ROOT = Path(__file__).resolve().parent.parent
OUT_DIR = REPO_ROOT / "assets" / "screenshots"
GIF_OUT = REPO_ROOT / "assets" / "demo.gif"
CONFIG_PATH = Path(os.environ["APPDATA"]) / "Veloce" / "config.toml"

COMMON_TAIL = """
search_engine = "DuckDuckGo"
adblock_enabled = true
tracker_block_enabled = true
strip_tracking_params = true
rounded_tabs = true
show_tab_close_buttons = true
frameless_window = true
vertical_tabs_width = 230.0
webview_corner_gap = 6.0
ui_scale = 1.0
app_title = "Veloce"

[[bookmarks]]
title = "GitHub"
url = "https://github.com"

[[bookmarks]]
title = "Rust Docs"
url = "https://doc.rust-lang.org"

[[bookmarks]]
title = "DuckDuckGo"
url = "https://duckduckgo.com"

[[bookmarks]]
title = "Wikipedia"
url = "https://www.wikipedia.org"

[[bookmarks]]
title = "YouTube"
url = "https://www.youtube.com"

[[workspaces]]
id = "main"
name = "Personal"
color = [212, 212, 218]
profile_name = "ws-main"
badge = "P"

[[workspaces]]
id = "work"
name = "Work"
color = [161, 161, 170]
profile_name = "ws-work"
badge = "W"

[[workspaces]]
id = "dev"
name = "Dev Lab"
color = [113, 113, 122]
profile_name = "ws-dev"
badge = "D"

[[notes]]
id = "welcome"
title = "Scratchpad"
content = "Veloce Notes\\n\\n- Ctrl+T: New Tab\\n- Ctrl+L: Focus Address Bar\\n- Ctrl+B: Toggle Sidebar\\n- Ctrl+Shift+H: Open Hub"
updated_at = 0

[[web_panels]]
id = "ddg"
name = "Quick Search"
url = "https://duckduckgo.com"
badge = "S"

[[web_panels]]
id = "wiki"
name = "Wikipedia"
url = "https://en.m.wikipedia.org"
badge = "W"

[[web_panels]]
id = "github"
name = "GitHub"
url = "https://github.com"
badge = "G"
"""

SCENES: list[tuple[str, str, str]] = [
    (
        "01-newtab-black-grey.png",
        "Default Black & Grey + Vertical Tabs",
        """
config_version = 3
theme_preset = "ObsidianAmoled"
accent_color = [212, 212, 218]
tab_layout = "Vertical"
url_bar_position = "Top"
sidebar_side = "Right"
sidebar_visible = true
vertical_tabs_collapsed = false
app_icon = "ObsidianMono"
active_workspace_id = "main"
homepage = "veloce://newtab"
"""
        + COMMON_TAIL,
    ),
    (
        "02-hub-customization.png",
        "Customization Hub (veloce://hub)",
        """
config_version = 3
theme_preset = "ObsidianAmoled"
accent_color = [212, 212, 218]
tab_layout = "Vertical"
url_bar_position = "Top"
sidebar_side = "Right"
sidebar_visible = true
vertical_tabs_collapsed = false
app_icon = "ObsidianMono"
active_workspace_id = "main"
homepage = "veloce://hub"
"""
        + COMMON_TAIL,
    ),
    (
        "03-catppuccin-horizontal.png",
        "Catppuccin Mocha + Horizontal Tabs + Bottom Omnibar",
        """
config_version = 3
theme_preset = "CatppuccinMocha"
accent_color = [203, 166, 247]
tab_layout = "Horizontal"
url_bar_position = "Bottom"
sidebar_side = "Right"
sidebar_visible = true
vertical_tabs_collapsed = false
app_icon = "VeloceViolet"
active_workspace_id = "work"
homepage = "veloce://hub"
"""
        + COMMON_TAIL,
    ),
    (
        "04-tokyonight-multirow.png",
        "Tokyo Night + Multi-Row Tabs + Left Sidebar",
        """
config_version = 3
theme_preset = "TokyoNight"
accent_color = [122, 162, 247]
tab_layout = "MultiRow"
url_bar_position = "Top"
sidebar_side = "Left"
sidebar_visible = true
vertical_tabs_collapsed = false
app_icon = "CyberCyan"
active_workspace_id = "dev"
homepage = "veloce://newtab"
"""
        + COMMON_TAIL,
    ),
    (
        "05-dawn-light-rail.png",
        "Dawn Light + Collapsed Tab Rail",
        """
config_version = 3
theme_preset = "DawnLight"
accent_color = [37, 99, 235]
tab_layout = "Vertical"
url_bar_position = "Top"
sidebar_side = "Right"
sidebar_visible = false
vertical_tabs_collapsed = true
app_icon = "PhoenixOrange"
active_workspace_id = "main"
homepage = "veloce://hub"
"""
        + COMMON_TAIL,
    ),
]


def find_veloce_exe() -> Path:
    candidates = [
        REPO_ROOT / "target" / "release" / "veloce.exe",
        Path(os.environ.get("LOCALAPPDATA", "")) / "Veloce" / "veloce.exe",
    ]
    for c in candidates:
        if c.is_file():
            return c
    raise FileNotFoundError("Could not find veloce.exe in target/release or %LOCALAPPDATA%/Veloce.")


def find_main_hwnd(pid: int, timeout: float = 10.0) -> int | None:
    deadline = time.time() + timeout
    while time.time() < deadline:
        found: list[int] = []

        def cb(hwnd: int, _extra: object) -> bool:
            _, wpid = win32process.GetWindowThreadProcessId(hwnd)
            if wpid == pid and win32gui.IsWindowVisible(hwnd):
                title = win32gui.GetWindowText(hwnd)
                l, t, r, b = win32gui.GetWindowRect(hwnd)
                if title and (r - l) >= 600 and (b - t) >= 400:
                    found.append(hwnd)
            return True

        win32gui.EnumWindows(cb, None)
        if found:
            return found[0]
        time.sleep(0.25)
    return None


def focus_and_capture(hwnd: int) -> Image.Image:
    try:
        win32gui.ShowWindow(hwnd, win32con.SW_RESTORE)
        # Put on top of any existing windows and center cleanly on primary screen.
        sw = ctypes.windll.user32.GetSystemMetrics(0)
        sh = ctypes.windll.user32.GetSystemMetrics(1)
        w, h = min(1360, sw - 40), min(820, sh - 60)
        x = max(0, (sw - w) // 2)
        y = max(0, (sh - h) // 2)
        win32gui.SetWindowPos(
            hwnd,
            win32con.HWND_TOPMOST,
            x,
            y,
            w,
            h,
            win32con.SWP_SHOWWINDOW,
        )
        win32gui.SetForegroundWindow(hwnd)
    except Exception:
        pass
    time.sleep(1.1)

    l, t, r, b = win32gui.GetWindowRect(hwnd)
    bbox = (l, t, r, b)
    try:
        im = ImageGrab.grab(bbox=bbox, all_screens=True)
        if len(im.resize((40, 24)).getcolors(960) or []) > 2:
            return im
    except Exception:
        pass

    w, h = r - l, b - t
    hwnd_dc = win32gui.GetWindowDC(hwnd)
    mfc_dc = win32ui.CreateDCFromHandle(hwnd_dc)
    save_dc = mfc_dc.CreateCompatibleDC()
    bmp = win32ui.CreateBitmap()
    bmp.CreateCompatibleBitmap(mfc_dc, w, h)
    save_dc.SelectObject(bmp)
    ctypes.windll.user32.PrintWindow(hwnd, save_dc.GetSafeHdc(), 2)
    im = Image.frombuffer("RGB", (w, h), bmp.GetBitmapBits(True), "raw", "BGRX", 0, 1)
    win32gui.DeleteObject(bmp.GetHandle())
    save_dc.DeleteDC()
    mfc_dc.DeleteDC()
    win32gui.ReleaseDC(hwnd, hwnd_dc)
    return im


def measure_ram(pid: int) -> dict:
    ps = f"""
$proc = Get-Process -Id {pid} -ErrorAction SilentlyContinue
$wv = @(Get-CimInstance Win32_Process | Where-Object {{ $_.Name -eq 'msedgewebview2.exe' -and $_.CommandLine -like '*Veloce*' }})
$wvWs = 0L; $wvPriv = 0L
foreach ($w in $wv) {{
    $wp = Get-Process -Id $w.ProcessId -ErrorAction SilentlyContinue
    if ($wp) {{ $wvWs += $wp.WorkingSet64; $wvPriv += $wp.PrivateMemorySize64 }}
}}
$shellWs = if ($proc) {{ $proc.WorkingSet64 }} else {{ 0L }}
$shellPriv = if ($proc) {{ $proc.PrivateMemorySize64 }} else {{ 0L }}
[PSCustomObject]@{{
    shell_working_set_mb = [math]::Round($shellWs / 1MB, 1)
    shell_private_mb = [math]::Round($shellPriv / 1MB, 1)
    webview_procs = $wv.Count
    webview_working_set_mb = [math]::Round($wvWs / 1MB, 1)
    webview_private_mb = [math]::Round($wvPriv / 1MB, 1)
    total_working_set_mb = [math]::Round(($shellWs + $wvWs) / 1MB, 1)
    total_private_mb = [math]::Round(($shellPriv + $wvPriv) / 1MB, 1)
}} | ConvertTo-Json
"""
    raw = subprocess.check_output(["powershell", "-NoProfile", "-Command", ps]).decode()
    return json.loads(raw)


def launch_scene(exe: Path, toml_cfg: str) -> tuple[subprocess.Popen, int | None]:
    CONFIG_PATH.parent.mkdir(parents=True, exist_ok=True)
    CONFIG_PATH.write_text(toml_cfg.strip() + "\n", encoding="utf-8")
    proc = subprocess.Popen([str(exe)], cwd=str(exe.parent))
    hwnd = find_main_hwnd(proc.pid)
    time.sleep(1.8)
    return proc, hwnd


def stop_proc(proc: subprocess.Popen) -> None:
    proc.terminate()
    try:
        proc.wait(timeout=4)
    except Exception:
        proc.kill()
    time.sleep(0.5)


def build_gif(image_paths: list[Path], gif_path: Path) -> None:
    ffmpeg = shutil.which("ffmpeg")
    if not ffmpeg:
        print("WARN: ffmpeg not found on PATH; skipping demo.gif generation.")
        return

    tmp = Path(tempfile.mkdtemp(prefix="veloce_gif_"))
    try:
        target_w, target_h = 1024, 618
        norm: list[Path] = []
        for idx, p in enumerate(image_paths):
            im = Image.open(p).convert("RGB").resize((target_w, target_h), Image.Resampling.LANCZOS)
            out = tmp / f"frame_{idx:02d}.png"
            im.save(out)
            norm.append(out)

        inputs: list[str] = []
        filters: list[str] = []
        hold = 2.0
        fade = 0.45
        for idx, p in enumerate(norm):
            inputs += ["-loop", "1", "-t", str(hold + fade), "-i", str(p)]
            filters.append(f"[{idx}:v]fps=12,format=rgba,settb=AVTB[v{idx}]")

        prev = "v0"
        for idx in range(1, len(norm)):
            offset = idx * hold
            nxt = f"x{idx}"
            filters.append(f"[{prev}][v{idx}]xfade=transition=fade:duration={fade}:offset={offset:.2f}[{nxt}]")
            prev = nxt
        filters.append(
            f"[{prev}]split[s0][s1];"
            "[s0]palettegen=max_colors=128:stats_mode=diff[p];"
            "[s1][p]paletteuse=dither=bayer:bayer_scale=3"
        )
        cmd = [ffmpeg, "-y", "-hide_banner", "-loglevel", "error", *inputs, "-filter_complex", ";".join(filters), str(gif_path)]
        subprocess.run(cmd, check=True)
        print(f"Saved animated GIF: {gif_path} ({gif_path.stat().st_size / (1024 * 1024):.2f} MB)")
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def main() -> None:
    exe = find_veloce_exe()
    OUT_DIR.mkdir(parents=True, exist_ok=True)

    # Backup exact original config.toml bytes before touching anything.
    had_config = CONFIG_PATH.is_file()
    orig_bytes = CONFIG_PATH.read_bytes() if had_config else b""
    orig_sha = hashlib.sha256(orig_bytes).hexdigest() if had_config else None

    captured: list[Path] = []
    metrics: dict = {"exe_mib": round(exe.stat().st_size / (1024 * 1024), 2)}

    try:
        print(f"Using binary: {exe} ({metrics['exe_mib']} MiB)")
        print(f"Backed up config.toml ({len(orig_bytes)} bytes, will restore on exit).")

        for filename, label, cfg in SCENES:
            print(f"\nCapturing [{label}] ...")
            proc, hwnd = launch_scene(exe, cfg)
            try:
                if not hwnd:
                    print(f"  WARN: could not find window for {filename}")
                    continue
                if filename.startswith("01-"):
                    metrics["idle"] = measure_ram(proc.pid)
                    print(f"  Idle RAM: {metrics['idle']}")
                im = focus_and_capture(hwnd)
                out_path = OUT_DIR / filename
                im.save(out_path, optimize=True)
                digest = hashlib.sha256(out_path.read_bytes()).hexdigest()[:10]
                print(f"  Saved {out_path.name} ({im.size[0]}x{im.size[1]}, sha={digest})")
                captured.append(out_path)
            finally:
                stop_proc(proc)

        # Optional interactive Split View shot with real loaded websites.
        print("\n--- Optional: Live Split View + Real Web Tabs Shot ---")
        print("A fresh Veloce window will open. Open 2-4 tabs & click Split View (4 Grid),")
        print("then come back here and press ENTER to capture it (or type 's' + ENTER to skip).")
        proc, hwnd = launch_scene(exe, SCENES[0][2])
        try:
            choice = input("Press ENTER to capture live window ('s' to skip): ").strip().lower()
            if choice != "s" and hwnd:
                metrics["live_web"] = measure_ram(proc.pid)
                im = focus_and_capture(hwnd)
                out_path = OUT_DIR / "06-split-view.png"
                im.save(out_path, optimize=True)
                print(f"  Saved {out_path.name} ({im.size[0]}x{im.size[1]}) | RAM: {metrics['live_web']}")
                captured.append(out_path)
        finally:
            stop_proc(proc)
    finally:
        # Always restore exact original config.toml!
        if had_config:
            CONFIG_PATH.write_bytes(orig_bytes)
            restored_sha = hashlib.sha256(CONFIG_PATH.read_bytes()).hexdigest()
            assert restored_sha == orig_sha, "Config restore checksum mismatch!"
            print("\nRestored original config.toml (SHA-256 verified).")
        elif CONFIG_PATH.exists():
            CONFIG_PATH.unlink()
            print("\nRemoved temporary config.toml (none existed originally).")

    (OUT_DIR / "metrics.json").write_text(json.dumps(metrics, indent=2), encoding="utf-8")
    if captured:
        build_gif(captured, GIF_OUT)
    print("\nDone! Files saved in:", OUT_DIR)


if __name__ == "__main__":
    main()

use egui::{ColorImage, TextureHandle, TextureOptions};
use image::{DynamicImage, ImageFormat, Rgba, RgbaImage, imageops::FilterType};
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, IPersistFile};
use windows::Win32::UI::Shell::{
    FOLDERID_Desktop, FOLDERID_Programs, IShellLinkW, KF_FLAG_DEFAULT, SHGetKnownFolderPath,
    ShellLink,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIconFromResourceEx, DestroyIcon, HICON, ICON_BIG, ICON_SMALL, LR_DEFAULTCOLOR,
    SendMessageW, WM_SETICON,
};
use windows::core::{HSTRING, Interface};

use crate::config::{AppIconChoice, BrowserConfig};

pub struct ActiveAppIcon {
    pub texture: TextureHandle,
    hicon_big: Option<HICON>,
    hicon_small: Option<HICON>,
}

impl Drop for ActiveAppIcon {
    fn drop(&mut self) {
        unsafe {
            if let Some(h) = self.hicon_big.take() {
                let _ = DestroyIcon(h);
            }
            if let Some(h) = self.hicon_small.take() {
                let _ = DestroyIcon(h);
            }
        }
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

fn mix_rgb(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    [
        lerp(a[0] as f32, b[0] as f32, t).round() as u8,
        lerp(a[1] as f32, b[1] as f32, t).round() as u8,
        lerp(a[2] as f32, b[2] as f32, t).round() as u8,
    ]
}

fn sd_rounded_box(px: f32, py: f32, half_w: f32, half_h: f32, radius: f32) -> f32 {
    let qx = px.abs() - (half_w - radius);
    let qy = py.abs() - (half_h - radius);
    let out_x = qx.max(0.0);
    let out_y = qy.max(0.0);
    (out_x * out_x + out_y * out_y).sqrt() + qx.max(qy).min(0.0) - radius
}

fn dist_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let vx = bx - ax;
    let vy = by - ay;
    let wx = px - ax;
    let wy = py - ay;
    let len_sq = vx * vx + vy * vy;
    let t = if len_sq > 0.0 {
        ((wx * vx + wy * vy) / len_sq).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let dx = px - (ax + t * vx);
    let dy = py - (ay + t * vy);
    (dx * dx + dy * dy).sqrt()
}

pub fn render_preset_rgba(choice: &AppIconChoice, size: u32) -> RgbaImage {
    let (c1, c2, mark_a, mark_b) = match choice {
        AppIconChoice::VeloceViolet => (
            [72, 46, 200],
            [164, 82, 255],
            [255, 255, 255],
            [94, 234, 212],
        ),
        AppIconChoice::PhoenixOrange => (
            [224, 62, 45],
            [255, 146, 43],
            [255, 250, 240],
            [253, 224, 71],
        ),
        AppIconChoice::ObsidianMono => {
            ([14, 14, 16], [42, 42, 48], [244, 244, 248], [160, 160, 170])
        }
        AppIconChoice::CyberCyan => ([10, 42, 74], [6, 182, 212], [236, 254, 255], [56, 189, 248]),
        AppIconChoice::CustomFile(_) => (
            [72, 46, 200],
            [164, 82, 255],
            [255, 255, 255],
            [94, 234, 212],
        ),
    };

    let mut img = RgbaImage::new(size, size);
    let s = size as f32;
    for y in 0..size {
        for x in 0..size {
            let nx = (x as f32 + 0.5) / s * 2.0 - 1.0;
            let ny = (y as f32 + 0.5) / s * 2.0 - 1.0;

            let box_d = sd_rounded_box(nx, ny, 0.88, 0.88, 0.34);
            let bg_alpha = (0.5 - box_d * (s * 0.5)).clamp(0.0, 1.0);
            if bg_alpha <= 0.001 {
                img.put_pixel(x, y, Rgba([0, 0, 0, 0]));
                continue;
            }

            let grad_t = ((nx + ny) * 0.5 + 1.0) * 0.5;
            let mut rgb = mix_rgb(c1, c2, grad_t);

            // Subtle top-left glass sheen
            let sheen =
                (1.0 - ((nx + 0.35).powi(2) + (ny + 0.45).powi(2)).sqrt() * 0.9).clamp(0.0, 1.0);
            rgb = mix_rgb(rgb, [255, 255, 255], sheen * 0.16);

            // Crisp geometric V-wing mark
            let d_left = dist_segment(nx, ny, -0.44, -0.34, 0.0, 0.42);
            let d_right = dist_segment(nx, ny, 0.46, -0.38, 0.0, 0.42);
            let d_wing = dist_segment(nx, ny, 0.08, 0.02, 0.50, -0.22);
            let stroke = 0.115;
            let mark_d = d_left.min(d_right).min(d_wing) - stroke;
            let mark_alpha = (0.5 - mark_d * (s * 0.5)).clamp(0.0, 1.0);

            if mark_alpha > 0.0 {
                let mt = ((nx + 0.45) / 0.95).clamp(0.0, 1.0);
                let mrgb = mix_rgb(mark_a, mark_b, mt);
                rgb = mix_rgb(rgb, mrgb, mark_alpha);
            }

            img.put_pixel(
                x,
                y,
                Rgba([rgb[0], rgb[1], rgb[2], (bg_alpha * 255.0).round() as u8]),
            );
        }
    }
    img
}

pub fn load_icon_rgba(choice: &AppIconChoice, size: u32) -> RgbaImage {
    if let AppIconChoice::CustomFile(path) = choice {
        if let Ok(loaded) = image::open(path) {
            let resized = loaded.resize_exact(size, size, FilterType::Lanczos3);
            return resized.to_rgba8();
        }
    }
    render_preset_rgba(choice, size)
}

pub fn write_ico_to_disk(rgba: &RgbaImage, path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let dyn_img = DynamicImage::ImageRgba8(rgba.clone());
    let resized_256 = dyn_img.resize_exact(256, 256, FilterType::Lanczos3);
    resized_256
        .save_with_format(path, ImageFormat::Ico)
        .map_err(|e| e.to_string())
}

fn rgba_to_hicon(rgba: &RgbaImage, target_px: i32) -> Option<HICON> {
    let resized = DynamicImage::ImageRgba8(rgba.clone()).resize_exact(
        target_px as u32,
        target_px as u32,
        FilterType::Lanczos3,
    );
    let mut png_bytes = std::io::Cursor::new(Vec::new());
    resized.write_to(&mut png_bytes, ImageFormat::Png).ok()?;
    let bytes = png_bytes.into_inner();
    let hicon = unsafe {
        CreateIconFromResourceEx(
            &bytes,
            true,
            0x0003_0000,
            target_px,
            target_px,
            LR_DEFAULTCOLOR,
        )
    }
    .ok()?;
    Some(hicon)
}

pub fn apply_app_icon(
    ctx: &egui::Context,
    hwnd: Option<HWND>,
    choice: &AppIconChoice,
) -> ActiveAppIcon {
    let rgba = load_icon_rgba(choice, 128);
    let ico_path = BrowserConfig::data_dir().join("custom_app_icon.ico");
    let _ = write_ico_to_disk(&rgba, &ico_path);

    let color_img = ColorImage::from_rgba_unmultiplied(
        [rgba.width() as usize, rgba.height() as usize],
        rgba.as_raw(),
    );
    let texture = ctx.load_texture("veloce_app_icon", color_img, TextureOptions::LINEAR);

    let hicon_big = rgba_to_hicon(&rgba, 64);
    let hicon_small = rgba_to_hicon(&rgba, 32);

    if let Some(hwnd) = hwnd {
        unsafe {
            if let Some(big) = hicon_big {
                let _ = SendMessageW(
                    hwnd,
                    WM_SETICON,
                    Some(WPARAM(ICON_BIG as usize)),
                    Some(LPARAM(big.0 as isize)),
                );
            }
            if let Some(small) = hicon_small {
                let _ = SendMessageW(
                    hwnd,
                    WM_SETICON,
                    Some(WPARAM(ICON_SMALL as usize)),
                    Some(LPARAM(small.0 as isize)),
                );
            }
        }
    }

    ActiveAppIcon {
        texture,
        hicon_big,
        hicon_small,
    }
}

pub fn create_or_update_shortcuts(app_title: &str) -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let ico_path = BrowserConfig::data_dir().join("custom_app_icon.ico");
    if !ico_path.is_file() {
        return Err("Custom icon .ico has not been written yet".into());
    }
    let clean_title: String = app_title
        .chars()
        .filter(|c| !matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
        .collect();
    let title = if clean_title.trim().is_empty() {
        "Veloce".to_string()
    } else {
        clean_title.trim().to_string()
    };

    let mut updated = Vec::new();
    for folder_id in [FOLDERID_Desktop, FOLDERID_Programs] {
        if let Ok(pwstr) = unsafe { SHGetKnownFolderPath(&folder_id, KF_FLAG_DEFAULT, None) } {
            let folder = unsafe { pwstr.to_string() }.ok();
            unsafe { windows::Win32::System::Com::CoTaskMemFree(Some(pwstr.0 as *const _)) };
            if let Some(dir) = folder {
                let lnk_path = PathBuf::from(dir).join(format!("{title}.lnk"));
                if write_shortcut(&lnk_path, &exe, &ico_path, &title).is_ok() {
                    updated.push(lnk_path.display().to_string());
                }
            }
        }
    }
    if updated.is_empty() {
        Err("Could not write Desktop or Start Menu shortcut".into())
    } else {
        Ok(format!("Updated shortcut(s): {}", updated.join(", ")))
    }
}

fn write_shortcut(lnk: &Path, exe: &Path, ico: &Path, desc: &str) -> windows::core::Result<()> {
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        link.SetPath(&HSTRING::from(exe.as_os_str()))?;
        if let Some(dir) = exe.parent() {
            link.SetWorkingDirectory(&HSTRING::from(dir.as_os_str()))?;
        }
        link.SetDescription(&HSTRING::from(desc))?;
        link.SetIconLocation(&HSTRING::from(ico.as_os_str()), 0)?;
        let pf: IPersistFile = link.cast()?;
        pf.Save(&HSTRING::from(lnk.as_os_str()), true)?;
        Ok(())
    }
}

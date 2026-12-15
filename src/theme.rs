use egui::{Color32, CornerRadius, Margin, Stroke, Style, Visuals};

use crate::config::{BrowserConfig, ThemePreset};

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    pub bg_base: Color32,
    pub bg_panel: Color32,
    pub bg_elevated: Color32,
    pub bg_hover: Color32,
    pub bg_input: Color32,
    pub text_primary: Color32,
    pub text_muted: Color32,
    pub border: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub danger: Color32,
    pub success: Color32,
    pub warning: Color32,
}

fn c3(rgb: [u8; 3]) -> Color32 {
    Color32::from_rgb(rgb[0], rgb[1], rgb[2])
}

fn alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
    let inv = 1.0 - t;
    Color32::from_rgb(
        (a.r() as f32 * inv + b.r() as f32 * t).round() as u8,
        (a.g() as f32 * inv + b.g() as f32 * t).round() as u8,
        (a.b() as f32 * inv + b.b() as f32 * t).round() as u8,
    )
}

impl Palette {
    pub fn from_config(cfg: &BrowserConfig) -> Self {
        let accent = c3(cfg.accent_color);
        match cfg.theme_preset {
            ThemePreset::FloorpDark => Self {
                dark: true,
                bg_base: Color32::from_rgb(18, 19, 26),
                bg_panel: Color32::from_rgb(26, 28, 38),
                bg_elevated: Color32::from_rgb(36, 39, 52),
                bg_hover: Color32::from_rgb(47, 51, 68),
                bg_input: Color32::from_rgb(14, 15, 21),
                text_primary: Color32::from_rgb(238, 240, 248),
                text_muted: Color32::from_rgb(148, 154, 178),
                border: Color32::from_rgb(50, 54, 72),
                accent,
                accent_soft: alpha(accent, 42),
                danger: Color32::from_rgb(248, 113, 113),
                success: Color32::from_rgb(52, 211, 153),
                warning: Color32::from_rgb(251, 191, 36),
            },
            ThemePreset::MidnightMica => Self {
                dark: true,
                bg_base: Color32::from_rgb(13, 17, 26),
                bg_panel: Color32::from_rgb(19, 25, 38),
                bg_elevated: Color32::from_rgb(28, 36, 54),
                bg_hover: Color32::from_rgb(38, 49, 72),
                bg_input: Color32::from_rgb(11, 14, 22),
                text_primary: Color32::from_rgb(232, 238, 252),
                text_muted: Color32::from_rgb(138, 152, 184),
                border: Color32::from_rgb(44, 56, 82),
                accent,
                accent_soft: alpha(accent, 45),
                danger: Color32::from_rgb(248, 113, 113),
                success: Color32::from_rgb(52, 211, 153),
                warning: Color32::from_rgb(251, 191, 36),
            },
            ThemePreset::ObsidianAmoled => Self {
                dark: true,
                bg_base: Color32::from_rgb(4, 4, 6),
                bg_panel: Color32::from_rgb(11, 11, 15),
                bg_elevated: Color32::from_rgb(22, 22, 28),
                bg_hover: Color32::from_rgb(34, 34, 44),
                bg_input: Color32::from_rgb(0, 0, 0),
                text_primary: Color32::from_rgb(246, 247, 251),
                text_muted: Color32::from_rgb(135, 138, 156),
                border: Color32::from_rgb(36, 36, 46),
                accent,
                accent_soft: alpha(accent, 45),
                danger: Color32::from_rgb(248, 113, 113),
                success: Color32::from_rgb(52, 211, 153),
                warning: Color32::from_rgb(251, 191, 36),
            },
            ThemePreset::CatppuccinMocha => Self {
                dark: true,
                bg_base: Color32::from_rgb(24, 24, 37),
                bg_panel: Color32::from_rgb(30, 30, 46),
                bg_elevated: Color32::from_rgb(49, 50, 68),
                bg_hover: Color32::from_rgb(69, 71, 90),
                bg_input: Color32::from_rgb(17, 17, 27),
                text_primary: Color32::from_rgb(205, 214, 244),
                text_muted: Color32::from_rgb(166, 173, 200),
                border: Color32::from_rgb(69, 71, 90),
                accent,
                accent_soft: alpha(accent, 45),
                danger: Color32::from_rgb(243, 139, 168),
                success: Color32::from_rgb(166, 227, 161),
                warning: Color32::from_rgb(249, 226, 175),
            },
            ThemePreset::TokyoNight => Self {
                dark: true,
                bg_base: Color32::from_rgb(22, 22, 30),
                bg_panel: Color32::from_rgb(26, 27, 38),
                bg_elevated: Color32::from_rgb(36, 40, 59),
                bg_hover: Color32::from_rgb(52, 59, 88),
                bg_input: Color32::from_rgb(18, 19, 26),
                text_primary: Color32::from_rgb(192, 202, 245),
                text_muted: Color32::from_rgb(122, 134, 180),
                border: Color32::from_rgb(59, 66, 97),
                accent,
                accent_soft: alpha(accent, 45),
                danger: Color32::from_rgb(247, 118, 142),
                success: Color32::from_rgb(158, 206, 106),
                warning: Color32::from_rgb(224, 175, 104),
            },
            ThemePreset::DawnLight => Self {
                dark: false,
                bg_base: Color32::from_rgb(240, 242, 247),
                bg_panel: Color32::from_rgb(249, 250, 253),
                bg_elevated: Color32::from_rgb(230, 234, 242),
                bg_hover: Color32::from_rgb(218, 224, 236),
                bg_input: Color32::from_rgb(255, 255, 255),
                text_primary: Color32::from_rgb(22, 25, 36),
                text_muted: Color32::from_rgb(98, 106, 128),
                border: Color32::from_rgb(206, 212, 226),
                accent,
                accent_soft: alpha(accent, 34),
                danger: Color32::from_rgb(220, 38, 38),
                success: Color32::from_rgb(5, 150, 105),
                warning: Color32::from_rgb(217, 119, 6),
            },
            ThemePreset::Custom => {
                let bg_base = c3(cfg.custom_bg);
                let bg_panel = c3(cfg.custom_panel);
                let text_primary = c3(cfg.custom_text);
                let luma = 0.2126 * bg_base.r() as f32
                    + 0.7152 * bg_base.g() as f32
                    + 0.0722 * bg_base.b() as f32;
                let dark = luma < 128.0;
                let target = if dark { Color32::WHITE } else { Color32::BLACK };
                Self {
                    dark,
                    bg_base,
                    bg_panel,
                    bg_elevated: blend(bg_panel, target, 0.08),
                    bg_hover: blend(bg_panel, target, 0.14),
                    bg_input: blend(bg_base, Color32::BLACK, if dark { 0.25 } else { -0.05 }),
                    text_primary,
                    text_muted: blend(text_primary, bg_panel, 0.42),
                    border: blend(bg_panel, target, 0.16),
                    accent,
                    accent_soft: alpha(accent, 42),
                    danger: Color32::from_rgb(248, 113, 113),
                    success: Color32::from_rgb(52, 211, 153),
                    warning: Color32::from_rgb(251, 191, 36),
                }
            }
        }
    }

    pub fn apply_to_ctx(&self, ctx: &egui::Context, rounded_tabs: bool, compact: bool, scale: f32) {
        let mut visuals = if self.dark {
            Visuals::dark()
        } else {
            Visuals::light()
        };
        let r_sm = if rounded_tabs { 7 } else { 3 };
        let r_md = if rounded_tabs { 10 } else { 4 };

        visuals.panel_fill = self.bg_base;
        visuals.window_fill = self.bg_panel;
        visuals.extreme_bg_color = self.bg_input;
        visuals.faint_bg_color = self.bg_elevated;
        visuals.override_text_color = Some(self.text_primary);
        visuals.selection.bg_fill = self.accent_soft;
        visuals.selection.stroke = Stroke::new(1.0, self.accent);
        visuals.window_corner_radius = CornerRadius::same(r_md);
        visuals.window_stroke = Stroke::new(1.0, self.border);

        visuals.widgets.noninteractive.bg_fill = self.bg_panel;
        visuals.widgets.noninteractive.weak_bg_fill = self.bg_panel;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, self.border);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, self.text_primary);
        visuals.widgets.noninteractive.corner_radius = CornerRadius::same(r_sm);

        visuals.widgets.inactive.bg_fill = self.bg_elevated;
        visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
        visuals.widgets.inactive.bg_stroke = Stroke::NONE;
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, self.text_primary);
        visuals.widgets.inactive.corner_radius = CornerRadius::same(r_sm);

        visuals.widgets.hovered.bg_fill = self.bg_hover;
        visuals.widgets.hovered.weak_bg_fill = self.bg_hover;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, alpha(self.accent, 110));
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, self.text_primary);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(r_sm);

        visuals.widgets.active.bg_fill = self.accent_soft;
        visuals.widgets.active.weak_bg_fill = self.accent_soft;
        visuals.widgets.active.bg_stroke = Stroke::new(1.0, self.accent);
        visuals.widgets.active.fg_stroke = Stroke::new(1.0, self.text_primary);
        visuals.widgets.active.corner_radius = CornerRadius::same(r_sm);

        let mut style = Style {
            visuals,
            ..Default::default()
        };
        let pad = if compact { 4 } else { 7 };
        style.spacing.item_spacing = if compact {
            egui::vec2(5.0, 4.0)
        } else {
            egui::vec2(7.0, 6.0)
        };
        style.spacing.button_padding = egui::vec2(pad as f32 + 3.0, pad as f32 - 1.0);
        style.spacing.window_margin = Margin::same(if compact { 8 } else { 12 });
        style.spacing.scroll.bar_width = 5.0;

        let egui_theme = if self.dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        };
        ctx.set_theme(egui_theme);
        ctx.set_style_of(egui_theme, style);
        ctx.set_zoom_factor(scale.clamp(0.85, 1.5));
    }
}

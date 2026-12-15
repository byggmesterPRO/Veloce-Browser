use egui::{Align, Color32, CornerRadius, Frame, Layout, Margin, RichText, Sense, Stroke, Vec2};
use egui_phosphor::regular as ic;

use crate::browser_state::{BrowserState, HubSection};
use crate::config::{BrowserConfig, SplitLayout, TabLayout};
use crate::icon_manager::ActiveAppIcon;
use crate::theme::Palette;

use super::AppAction;

pub fn render_titlebar(
    ui: &mut egui::Ui,
    cfg: &BrowserConfig,
    state: &mut BrowserState,
    pal: &Palette,
    icon: Option<&ActiveAppIcon>,
    blocked_total: u64,
    actions: &mut Vec<AppAction>,
) {
    if !cfg.frameless_window {
        return;
    }

    let height = if cfg.compact_mode { 32.0 } else { 38.0 };

    egui::Panel::top("veloce_titlebar")
        .exact_size(height)
        .frame(
            Frame::NONE
                .fill(pal.bg_base)
                .inner_margin(Margin::symmetric(8, 4))
                .stroke(Stroke::new(1.0, pal.border)),
        )
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;

                // Custom live app icon + customizable browser title
                if let Some(app_icon) = icon {
                    let sz = if cfg.compact_mode { 18.0 } else { 20.0 };
                    let img = egui::Image::new(&app_icon.texture)
                        .fit_to_exact_size(Vec2::splat(sz))
                        .corner_radius(CornerRadius::same(5));
                    if ui
                        .add(egui::Button::image(img).frame(false))
                        .on_hover_text("Customize App Icon & Title")
                        .clicked()
                    {
                        actions.push(AppAction::OpenHub(HubSection::IdentityIcon));
                    }
                }
                ui.label(
                    RichText::new(&cfg.app_title)
                        .strong()
                        .size(13.0)
                        .color(pal.text_primary),
                );

                ui.add_space(4.0);

                // Workspace switcher pills (isolated profile containers)
                for ws in &cfg.workspaces {
                    let active = ws.id == cfg.active_workspace_id;
                    let ws_col = Color32::from_rgb(ws.color[0], ws.color[1], ws.color[2]);
                    let fill = if active {
                        Color32::from_rgba_unmultiplied(ws_col.r(), ws_col.g(), ws_col.b(), 44)
                    } else {
                        Color32::TRANSPARENT
                    };
                    let stroke = if active {
                        Stroke::new(1.0, ws_col)
                    } else {
                        Stroke::new(1.0, Color32::TRANSPARENT)
                    };
                    let btn = egui::Button::new(
                        RichText::new(format!("{} {}", ic::STACK, ws.name))
                            .size(11.5)
                            .color(if active {
                                pal.text_primary
                            } else {
                                pal.text_muted
                            }),
                    )
                    .fill(fill)
                    .stroke(stroke)
                    .corner_radius(CornerRadius::same(6));

                    if ui
                        .add(btn)
                        .on_hover_text(format!("Switch to {} isolated profile", ws.name))
                        .clicked()
                        && !active
                    {
                        actions.push(AppAction::SwitchWorkspace(ws.id.clone()));
                    }
                }

                // Quick Tab Layout switch pill
                let layout_icon = match cfg.tab_layout {
                    TabLayout::Vertical => ic::SIDEBAR_SIMPLE,
                    TabLayout::Horizontal => ic::TABS,
                    TabLayout::MultiRow => ic::ROWS,
                };
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new(layout_icon).size(13.5).color(pal.text_muted),
                        )
                        .fill(pal.bg_elevated)
                        .corner_radius(CornerRadius::same(6)),
                    )
                    .on_hover_text("Cycle Tab Layout (Vertical / Horizontal / Multi-row)")
                    .clicked()
                {
                    actions.push(AppAction::OpenHub(HubSection::Layout));
                }

                // Split view quick toggles
                for (layout, glyph, tip) in [
                    (SplitLayout::Single, ic::SQUARE, "Single View"),
                    (SplitLayout::TwoVertical, ic::COLUMNS, "2-Pane Split View"),
                    (SplitLayout::FourGrid, ic::SQUARES_FOUR, "4-Pane Split Grid"),
                ] {
                    let active = state.split_layout == layout;
                    let btn = egui::Button::new(RichText::new(glyph).size(13.5).color(if active {
                        pal.accent
                    } else {
                        pal.text_muted
                    }))
                    .fill(if active {
                        pal.accent_soft
                    } else {
                        Color32::TRANSPARENT
                    })
                    .corner_radius(CornerRadius::same(6));
                    if ui.add(btn).on_hover_text(tip).clicked() {
                        actions.push(AppAction::SetSplitLayout(layout));
                    }
                }

                // Right side: stats + window controls + drag area in remaining middle
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;

                    // Close / Maximize / Minimize
                    let close_btn =
                        egui::Button::new(RichText::new(ic::X).size(13.0).color(pal.text_primary))
                            .fill(Color32::TRANSPARENT)
                            .min_size(Vec2::new(28.0, 24.0))
                            .corner_radius(CornerRadius::same(6));
                    if ui.add(close_btn).on_hover_text("Close").clicked() {
                        actions.push(AppAction::CloseWindow);
                    }

                    let max_btn = egui::Button::new(
                        RichText::new(ic::SQUARE).size(12.0).color(pal.text_muted),
                    )
                    .fill(Color32::TRANSPARENT)
                    .min_size(Vec2::new(28.0, 24.0))
                    .corner_radius(CornerRadius::same(6));
                    if ui
                        .add(max_btn)
                        .on_hover_text("Maximize / Restore")
                        .clicked()
                    {
                        actions.push(AppAction::ToggleMaximizeWindow);
                    }

                    let min_btn = egui::Button::new(
                        RichText::new(ic::MINUS).size(13.0).color(pal.text_muted),
                    )
                    .fill(Color32::TRANSPARENT)
                    .min_size(Vec2::new(28.0, 24.0))
                    .corner_radius(CornerRadius::same(6));
                    if ui.add(min_btn).on_hover_text("Minimize").clicked() {
                        actions.push(AppAction::MinimizeWindow);
                    }

                    // Hub button
                    let hub_btn = egui::Button::new(
                        RichText::new(format!("{} Hub", ic::SLIDERS_HORIZONTAL))
                            .size(11.5)
                            .color(pal.text_primary),
                    )
                    .fill(pal.bg_elevated)
                    .corner_radius(CornerRadius::same(6));
                    if ui
                        .add(hub_btn)
                        .on_hover_text("Open Veloce Customization Hub (Ctrl+Shift+H)")
                        .clicked()
                    {
                        actions.push(AppAction::OpenHub(HubSection::Layout));
                    }

                    // Sleep / RAM Saver badge
                    let (sleeping, total) = state.sleep_counts();
                    let sleep_btn = egui::Button::new(
                        RichText::new(format!("{} {sleeping}/{total} Asleep", ic::MOON_STARS))
                            .size(11.0)
                            .color(if sleeping > 0 {
                                pal.success
                            } else {
                                pal.text_muted
                            }),
                    )
                    .fill(pal.bg_panel)
                    .corner_radius(CornerRadius::same(6));
                    if ui
                        .add(sleep_btn)
                        .on_hover_text("Hibernate all background tabs now to free RAM")
                        .clicked()
                    {
                        actions.push(AppAction::HibernateInactive);
                    }

                    // Shield / Adblock counter
                    let shield_btn = egui::Button::new(
                        RichText::new(format!("{} {blocked_total}", ic::SHIELD_CHECK))
                            .size(11.0)
                            .color(if cfg.adblock_enabled {
                                pal.accent
                            } else {
                                pal.text_muted
                            }),
                    )
                    .fill(pal.bg_panel)
                    .corner_radius(CornerRadius::same(6));
                    if ui
                        .add(shield_btn)
                        .on_hover_text("Ads & Trackers blocked this session")
                        .clicked()
                    {
                        actions.push(AppAction::OpenHub(HubSection::Performance));
                    }

                    // Drag region fills the remaining space
                    let drag_rect = ui.available_rect_before_wrap();
                    if drag_rect.width() > 16.0 {
                        let resp = ui.allocate_rect(drag_rect, Sense::click_and_drag());
                        if resp.drag_started() {
                            actions.push(AppAction::StartWindowDrag);
                        }
                        if resp.double_clicked() {
                            actions.push(AppAction::ToggleMaximizeWindow);
                        }
                    }
                });
            });
        });
}

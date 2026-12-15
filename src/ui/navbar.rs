use egui::{Align, Color32, CornerRadius, Frame, Key, Layout, Margin, RichText, Stroke, Vec2};
use egui_phosphor::fill as ic_fill;
use egui_phosphor::regular as ic;

use crate::browser_state::{BrowserState, HubSection};
use crate::config::{BrowserConfig, SplitLayout, UrlBarPosition};
use crate::theme::Palette;

use super::AppAction;

pub fn render_navbar(
    ui: &mut egui::Ui,
    cfg: &mut BrowserConfig,
    state: &mut BrowserState,
    pal: &Palette,
    focus_url_requested: bool,
    actions: &mut Vec<AppAction>,
) {
    let focused = state.focused_tab().cloned();
    let can_back = focused.as_ref().is_some_and(|t| t.can_go_back);
    let can_fwd = focused.as_ref().is_some_and(|t| t.can_go_forward);
    let is_https = focused
        .as_ref()
        .is_some_and(|t| t.url.starts_with("https://"));
    let is_internal = focused.as_ref().is_some_and(|t| t.is_internal());
    let cur_url = focused.as_ref().map(|t| t.url.clone()).unwrap_or_default();
    let is_bookmarked = !cur_url.is_empty()
        && !cur_url.starts_with("veloce://")
        && cfg.bookmarks.iter().any(|b| b.url == cur_url);

    let bar_panel = match cfg.url_bar_position {
        UrlBarPosition::Top => egui::Panel::top("veloce_navbar"),
        UrlBarPosition::Bottom => egui::Panel::bottom("veloce_navbar"),
    };

    bar_panel
        .frame(
            Frame::NONE
                .fill(pal.bg_panel)
                .inner_margin(Margin::symmetric(10, 6))
                .stroke(Stroke::new(1.0, pal.border)),
        )
        .show(ui, |ui| {
            let bar_h = if cfg.compact_mode { 28.0 } else { 32.0 };
            let bar_w = ui.available_width();

            ui.allocate_ui_with_layout(
                Vec2::new(bar_w, bar_h),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;

                    // Navigation buttons
                    let nav_btn = |ui: &mut egui::Ui, glyph: &str, enabled: bool, tip: &str| {
                        let col = if enabled {
                            pal.text_primary
                        } else {
                            pal.text_muted
                        };
                        ui.add_enabled(
                            enabled,
                            egui::Button::new(RichText::new(glyph).size(14.0).color(col))
                                .fill(Color32::TRANSPARENT)
                                .min_size(Vec2::new(26.0, 26.0))
                                .corner_radius(CornerRadius::same(7)),
                        )
                        .on_hover_text(tip)
                    };

                    if let Some(tab) = &focused {
                        if nav_btn(ui, ic::ARROW_LEFT, can_back, "Back").clicked() {
                            actions.push(AppAction::GoBack(tab.id));
                        }
                        if nav_btn(ui, ic::ARROW_RIGHT, can_fwd, "Forward").clicked() {
                            actions.push(AppAction::GoForward(tab.id));
                        }
                        let reload_glyph = if tab.loading {
                            ic::X
                        } else {
                            ic::ARROW_CLOCKWISE
                        };
                        if nav_btn(ui, reload_glyph, !tab.is_internal(), "Reload (Ctrl+R)")
                            .clicked()
                        {
                            actions.push(AppAction::Reload(tab.id));
                        }
                    }
                    if nav_btn(ui, ic::HOUSE, true, "Home (New Tab)").clicked() {
                        actions.push(AppAction::NavigateFocused(cfg.homepage.clone()));
                    }

                    // Reserve exact right toolbar space first so address pill fills middle without overflow
                    let show_devtools = focused.as_ref().is_some_and(|t| !t.is_internal());
                    let show_star = !is_internal;
                    let right_w = 26.0 // sidebar toggle
                        + 26.0 // top/bottom toggle
                        + if show_devtools { 31.0 } else { 0.0 }
                        + 86.0 // split cycle button
                        + if show_star { 31.0 } else { 0.0 }
                        + 24.0;

                    let pill_w = (ui.available_width() - right_w).max(120.0);
                    let pill_h = bar_h - 2.0;

                    // Center Omnibar Pill
                    Frame::NONE
                        .fill(pal.bg_input)
                        .stroke(Stroke::new(
                            1.0,
                            if state.address_has_focus {
                                pal.accent
                            } else {
                                pal.border
                            },
                        ))
                        .corner_radius(CornerRadius::same(if cfg.rounded_tabs { 9 } else { 4 }))
                        .inner_margin(Margin::symmetric(10, 0))
                        .show(ui, |ui| {
                            ui.allocate_ui_with_layout(
                                Vec2::new((pill_w - 20.0).max(80.0), pill_h),
                                Layout::left_to_right(Align::Center),
                                |ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    let (sec_glyph, sec_col, sec_tip) = if is_internal {
                                        (ic::SPARKLE, pal.accent, "Veloce Page")
                                    } else if is_https {
                                        (ic::LOCK, pal.success, "HTTPS Encrypted")
                                    } else {
                                        (ic::GLOBE, pal.text_muted, "Address / Search")
                                    };
                                    ui.label(RichText::new(sec_glyph).size(13.0).color(sec_col))
                                        .on_hover_text(sec_tip);

                                    let blocked_count =
                                        focused.as_ref().map(|t| t.blocked_on_tab).unwrap_or(0);
                                    let pill_right_w =
                                        24.0 + if blocked_count > 0 { 44.0 } else { 0.0 };
                                    let edit_w =
                                        (ui.available_width() - pill_right_w - 4.0).max(50.0);

                                    let resp = ui.add_sized(
                                        [edit_w, pill_h],
                                        egui::TextEdit::singleline(&mut state.address_input)
                                            .frame(Frame::NONE)
                                            .align(egui::Align2::LEFT_CENTER)
                                            .hint_text(format!(
                                                "Search with {} or enter URL (Ctrl+L)…",
                                                cfg.search_engine.label()
                                            )),
                                    );

                                    if focus_url_requested || resp.gained_focus() {
                                        if focus_url_requested {
                                            resp.request_focus();
                                        }
                                        if let Some(mut text_state) =
                                            egui::TextEdit::load_state(ui.ctx(), resp.id)
                                        {
                                            let len = state.address_input.chars().count();
                                            text_state.cursor.set_char_range(Some(
                                                egui::text::CCursorRange::two(
                                                    egui::text::CCursor::new(0),
                                                    egui::text::CCursor::new(len),
                                                ),
                                            ));
                                            text_state.store(ui.ctx(), resp.id);
                                        }
                                    }

                                    state.address_has_focus = resp.has_focus();
                                    if (resp.lost_focus() || resp.has_focus())
                                        && ui.input(|i| i.key_pressed(Key::Enter))
                                    {
                                        let target = state.address_input.clone();
                                        resp.surrender_focus();
                                        actions.push(AppAction::NavigateFocused(target));
                                    }

                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.spacing_mut().item_spacing.x = 4.0;
                                        if ui
                                            .add(
                                                egui::Button::new(
                                                    RichText::new(ic::ARROW_RIGHT)
                                                        .size(13.0)
                                                        .color(pal.text_muted),
                                                )
                                                .fill(Color32::TRANSPARENT)
                                                .min_size(Vec2::new(22.0, 22.0)),
                                            )
                                            .on_hover_text("Go / Search")
                                            .clicked()
                                        {
                                            let target = state.address_input.clone();
                                            actions.push(AppAction::NavigateFocused(target));
                                        }
                                        if blocked_count > 0 {
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} {blocked_count}",
                                                    ic::SHIELD_CHECK
                                                ))
                                                .size(11.0)
                                                .color(pal.accent),
                                            )
                                            .on_hover_text("Ads/trackers blocked on this tab");
                                        }
                                    });
                                },
                            );
                        });

                    // Right-side controls cleanly aligned inside remaining toolbar width
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;

                        let sb_btn =
                            egui::Button::new(RichText::new(ic::SIDEBAR).size(14.5).color(
                                if cfg.sidebar_visible {
                                    pal.accent
                                } else {
                                    pal.text_muted
                                },
                            ))
                            .fill(if cfg.sidebar_visible {
                                pal.accent_soft
                            } else {
                                Color32::TRANSPARENT
                            })
                            .min_size(Vec2::new(26.0, 26.0))
                            .corner_radius(CornerRadius::same(7));
                        if ui
                            .add(sb_btn)
                            .on_hover_text("Toggle Sidebar (Ctrl+B)")
                            .clicked()
                        {
                            cfg.sidebar_visible = !cfg.sidebar_visible;
                            actions.push(AppAction::SaveConfig);
                        }

                        let pos_glyph = match cfg.url_bar_position {
                            UrlBarPosition::Top => ic::ALIGN_BOTTOM,
                            UrlBarPosition::Bottom => ic::ALIGN_TOP,
                        };
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(pos_glyph).size(14.0).color(pal.text_muted),
                                )
                                .fill(Color32::TRANSPARENT)
                                .min_size(Vec2::new(26.0, 26.0))
                                .corner_radius(CornerRadius::same(7)),
                            )
                            .on_hover_text("Move Address Bar Top / Bottom")
                            .clicked()
                        {
                            cfg.url_bar_position = match cfg.url_bar_position {
                                UrlBarPosition::Top => UrlBarPosition::Bottom,
                                UrlBarPosition::Bottom => UrlBarPosition::Top,
                            };
                            actions.push(AppAction::SaveConfig);
                        }

                        if let Some(tab) = &focused {
                            if !tab.is_internal()
                                && ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new(ic::CODE)
                                                .size(14.0)
                                                .color(pal.text_muted),
                                        )
                                        .fill(Color32::TRANSPARENT)
                                        .min_size(Vec2::new(26.0, 26.0))
                                        .corner_radius(CornerRadius::same(7)),
                                    )
                                    .on_hover_text("Inspect / DevTools (F12)")
                                    .clicked()
                            {
                                actions.push(AppAction::OpenDevTools(tab.id));
                            }
                        }

                        let next_split = match state.split_layout {
                            SplitLayout::Single => SplitLayout::TwoVertical,
                            SplitLayout::TwoVertical => SplitLayout::TwoHorizontal,
                            SplitLayout::TwoHorizontal => SplitLayout::ThreeLeftMain,
                            SplitLayout::ThreeLeftMain => SplitLayout::FourGrid,
                            SplitLayout::FourGrid => SplitLayout::Single,
                        };
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(format!(
                                        "{} {}",
                                        ic::COLUMNS,
                                        state.split_layout.label()
                                    ))
                                    .size(11.5)
                                    .color(
                                        if state.split_layout != SplitLayout::Single {
                                            pal.accent
                                        } else {
                                            pal.text_muted
                                        },
                                    ),
                                )
                                .fill(if state.split_layout != SplitLayout::Single {
                                    pal.accent_soft
                                } else {
                                    pal.bg_elevated
                                })
                                .min_size(Vec2::new(72.0, 26.0))
                                .corner_radius(CornerRadius::same(7)),
                            )
                            .on_hover_text("Cycle Split View (1 / 2V / 2H / 3 / 4 Grid)")
                            .clicked()
                        {
                            actions.push(AppAction::SetSplitLayout(next_split));
                        }

                        if !is_internal {
                            let star_glyph = if is_bookmarked {
                                ic_fill::STAR
                            } else {
                                ic::STAR
                            };
                            let star_col = if is_bookmarked {
                                pal.warning
                            } else {
                                pal.text_muted
                            };
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(star_glyph).size(14.0).color(star_col),
                                    )
                                    .fill(Color32::TRANSPARENT)
                                    .min_size(Vec2::new(26.0, 26.0))
                                    .corner_radius(CornerRadius::same(7)),
                                )
                                .on_hover_text("Bookmark this page")
                                .clicked()
                            {
                                actions.push(AppAction::ToggleBookmarkFocused);
                            }
                        }
                    });
                },
            );

            // Non-overlapping inline autocomplete strip while address bar is focused (never hidden behind WebView2!)
            if state.address_has_focus && !state.address_input.trim().is_empty() {
                let q = state.address_input.trim().to_ascii_lowercase();
                let mut matches: Vec<(String, String, bool)> = Vec::new();
                for b in &cfg.bookmarks {
                    if b.title.to_ascii_lowercase().contains(&q)
                        || b.url.to_ascii_lowercase().contains(&q)
                    {
                        matches.push((b.title.clone(), b.url.clone(), true));
                    }
                    if matches.len() >= 4 {
                        break;
                    }
                }
                for h in &cfg.history {
                    if matches.len() >= 6 {
                        break;
                    }
                    if !matches.iter().any(|(_, u, _)| u == &h.url)
                        && (h.title.to_ascii_lowercase().contains(&q)
                            || h.url.to_ascii_lowercase().contains(&q))
                    {
                        matches.push((h.title.clone(), h.url.clone(), false));
                    }
                }
                if !matches.is_empty() {
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new("Quick Jump:")
                                .size(11.0)
                                .color(pal.text_muted),
                        );
                        for (title, url, is_bm) in matches {
                            let prefix = if is_bm { ic_fill::STAR } else { ic::CLOCK };
                            let label = if title.chars().count() > 26 {
                                title.chars().take(25).collect::<String>() + "…"
                            } else {
                                title
                            };
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(format!("{prefix} {label}"))
                                            .size(11.5)
                                            .color(pal.text_primary),
                                    )
                                    .fill(pal.bg_elevated)
                                    .corner_radius(CornerRadius::same(6)),
                                )
                                .on_hover_text(&url)
                                .clicked()
                            {
                                state.address_has_focus = false;
                                actions.push(AppAction::NavigateFocused(url));
                            }
                        }
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(format!("{} Hub", ic::SLIDERS_HORIZONTAL))
                                        .size(11.0)
                                        .color(pal.accent),
                                )
                                .fill(pal.accent_soft)
                                .corner_radius(CornerRadius::same(6)),
                            )
                            .clicked()
                        {
                            state.address_has_focus = false;
                            actions.push(AppAction::OpenHub(HubSection::Layout));
                        }
                    });
                }
            }
        });
}

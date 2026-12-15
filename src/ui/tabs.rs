use egui::{
    Align, Color32, CornerRadius, Frame, Layout, Margin, RichText, ScrollArea, Sense, Stroke, Vec2,
};
use egui_phosphor::regular as ic;

use crate::browser_state::{BrowserState, Tab, TabSleepState};
use crate::config::{BrowserConfig, SidebarSide, TabLayout};
use crate::theme::Palette;

use super::AppAction;

pub fn render_tabs(
    ui: &mut egui::Ui,
    cfg: &mut BrowserConfig,
    state: &mut BrowserState,
    pal: &Palette,
    actions: &mut Vec<AppAction>,
) {
    match cfg.tab_layout {
        TabLayout::Vertical => render_vertical_tabs(ui, cfg, state, pal, actions),
        TabLayout::Horizontal => render_horizontal_tabs(ui, cfg, state, pal, false, actions),
        TabLayout::MultiRow => render_horizontal_tabs(ui, cfg, state, pal, true, actions),
    }
}

fn tab_glyph(tab: &Tab) -> &'static str {
    if tab.url == "veloce://hub" {
        ic::SLIDERS_HORIZONTAL
    } else if tab.url == "veloce://newtab" {
        ic::SPARKLE
    } else if tab.loading {
        ic::CIRCLE_NOTCH
    } else if tab.sleep_state != TabSleepState::Awake {
        ic::MOON_STARS
    } else {
        ic::GLOBE
    }
}

fn render_vertical_tabs(
    ui: &mut egui::Ui,
    cfg: &mut BrowserConfig,
    state: &mut BrowserState,
    pal: &Palette,
    actions: &mut Vec<AppAction>,
) {
    let width = if cfg.vertical_tabs_collapsed {
        50.0
    } else {
        cfg.vertical_tabs_width.clamp(165.0, 360.0)
    };
    let panel = if cfg.sidebar_side == SidebarSide::Right {
        egui::Panel::left("veloce_vertical_tabs")
    } else {
        egui::Panel::right("veloce_vertical_tabs")
    };

    let resp = panel
        .resizable(!cfg.vertical_tabs_collapsed)
        .default_size(width)
        .min_size(if cfg.vertical_tabs_collapsed {
            50.0
        } else {
            165.0
        })
        .max_size(if cfg.vertical_tabs_collapsed {
            50.0
        } else {
            360.0
        })
        .frame(
            Frame::NONE
                .fill(pal.bg_panel)
                .inner_margin(Margin::same(8))
                .stroke(Stroke::new(1.0, pal.border)),
        )
        .show(ui, |ui| {
            let ws = cfg.active_workspace().clone();
            let ws_col = Color32::from_rgb(ws.color[0], ws.color[1], ws.color[2]);

            // Header row: Workspace title + Collapse + New Tab
            ui.horizontal(|ui| {
                if !cfg.vertical_tabs_collapsed {
                    ui.label(
                        RichText::new(format!("{} {}", ic::STACK, ws.name))
                            .strong()
                            .size(12.5)
                            .color(ws_col),
                    );
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(ic::PLUS).size(13.5).color(pal.text_primary),
                            )
                            .fill(pal.accent_soft)
                            .stroke(Stroke::new(1.0, pal.accent))
                            .corner_radius(CornerRadius::same(6)),
                        )
                        .on_hover_text("New Tab (Ctrl+T)")
                        .clicked()
                    {
                        actions.push(AppAction::NewTab(None));
                    }
                    let col_icon = if cfg.vertical_tabs_collapsed {
                        ic::ARROW_LINE_RIGHT
                    } else {
                        ic::ARROW_LINE_LEFT
                    };
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(col_icon).size(13.0).color(pal.text_muted),
                            )
                            .fill(Color32::TRANSPARENT),
                        )
                        .on_hover_text("Toggle Compact Icon Rail")
                        .clicked()
                    {
                        cfg.vertical_tabs_collapsed = !cfg.vertical_tabs_collapsed;
                        actions.push(AppAction::SaveConfig);
                    }
                });
            });

            if !cfg.vertical_tabs_collapsed {
                ui.add_space(6.0);
                Frame::NONE
                    .fill(pal.bg_input)
                    .stroke(Stroke::new(1.0, pal.border))
                    .corner_radius(CornerRadius::same(if cfg.rounded_tabs { 8 } else { 4 }))
                    .inner_margin(Margin::symmetric(8, 5))
                    .show(ui, |ui| {
                        let fw = ui.available_width();
                        ui.allocate_ui_with_layout(
                            Vec2::new(fw, 18.0),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                ui.label(
                                    RichText::new(ic::MAGNIFYING_GLASS)
                                        .size(12.5)
                                        .color(pal.text_muted),
                                );
                                let clear_w = if state.tab_search_query.is_empty() {
                                    0.0
                                } else {
                                    20.0
                                };
                                let edit_w = (ui.available_width() - clear_w).max(40.0);
                                ui.add_sized(
                                    [edit_w, 18.0],
                                    egui::TextEdit::singleline(&mut state.tab_search_query)
                                        .frame(Frame::NONE)
                                        .align(egui::Align2::LEFT_CENTER)
                                        .hint_text("Filter tabs…"),
                                );
                                if !state.tab_search_query.is_empty()
                                    && ui
                                        .add(
                                            egui::Button::new(
                                                RichText::new(ic::X)
                                                    .size(11.0)
                                                    .color(pal.text_muted),
                                            )
                                            .fill(Color32::TRANSPARENT)
                                            .min_size(Vec2::splat(16.0)),
                                        )
                                        .on_hover_text("Clear filter")
                                        .clicked()
                                {
                                    state.tab_search_query.clear();
                                }
                            },
                        );
                    });
            }

            ui.add_space(6.0);

            let ws_tabs: Vec<Tab> = state
                .tabs_in_workspace(&cfg.active_workspace_id)
                .into_iter()
                .cloned()
                .collect();

            let row_h = if cfg.compact_mode { 28.0 } else { 32.0 };
            let spacing_y = if cfg.compact_mode { 3.0 } else { 4.0 };
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing.y = spacing_y;
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show_rows(ui, row_h, ws_tabs.len(), |ui, row_range| {
                        let full_w = ui.available_width().max(24.0);
                        for tab in &ws_tabs[row_range] {
                            let is_visible = state.is_tab_visible(tab.id);
                            let is_focused = state.focused_tab_id() == Some(tab.id);
                            let sleeping = tab.sleep_state != TabSleepState::Awake;
                            let radius = CornerRadius::same(if cfg.rounded_tabs { 8 } else { 3 });

                            let (row_rect, _) =
                                ui.allocate_exact_size(Vec2::new(full_w, row_h), Sense::hover());
                            let bg_shape_idx = ui.painter().add(egui::Shape::Noop);

                            let inner_rect = row_rect.shrink2(Vec2::new(7.0, 4.0));
                            let mut row_ui = ui.new_child(
                                egui::UiBuilder::new()
                                    .max_rect(inner_rect)
                                    .layout(Layout::left_to_right(Align::Center)),
                            );
                            row_ui.spacing_mut().item_spacing.x = 6.0;

                            let show_sleep = !tab.is_internal() && !is_visible && !sleeping;
                            let right_w = if cfg.vertical_tabs_collapsed {
                                0.0
                            } else {
                                (if cfg.show_tab_close_buttons {
                                    22.0
                                } else {
                                    0.0
                                }) + (if show_sleep { 22.0 } else { 0.0 })
                                    + (if tab.muted { 20.0 } else { 0.0 })
                            };

                            if cfg.vertical_tabs_collapsed {
                                row_ui.centered_and_justified(|ui| {
                                    let g_col = if sleeping {
                                        pal.text_muted
                                    } else if is_focused {
                                        pal.accent
                                    } else {
                                        pal.text_primary
                                    };
                                    ui.label(RichText::new(tab_glyph(tab)).size(15.0).color(g_col));
                                });
                            } else {
                                let g_col = if sleeping {
                                    pal.text_muted
                                } else if is_focused {
                                    pal.accent
                                } else {
                                    pal.text_primary
                                };
                                row_ui.label(RichText::new(tab_glyph(tab)).size(13.5).color(g_col));

                                let title_w = (row_ui.available_width() - right_w - 4.0).max(16.0);
                                let title_col = if sleeping {
                                    pal.text_muted
                                } else {
                                    pal.text_primary
                                };
                                row_ui.add_sized(
                                    [title_w, inner_rect.height()],
                                    egui::Label::new(
                                        RichText::new(tab.display_title())
                                            .size(12.2)
                                            .color(title_col),
                                    )
                                    .truncate()
                                    .selectable(false),
                                );

                                row_ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.spacing_mut().item_spacing.x = 2.0;
                                    if cfg.show_tab_close_buttons
                                        && ui
                                            .add(
                                                egui::Button::new(
                                                    RichText::new(ic::X)
                                                        .size(11.0)
                                                        .color(pal.text_muted),
                                                )
                                                .fill(Color32::TRANSPARENT)
                                                .min_size(Vec2::splat(20.0)),
                                            )
                                            .on_hover_text("Close Tab")
                                            .clicked()
                                    {
                                        actions.push(AppAction::CloseTab(tab.id));
                                    }

                                    if show_sleep
                                        && ui
                                            .add(
                                                egui::Button::new(
                                                    RichText::new(ic::MOON)
                                                        .size(11.0)
                                                        .color(pal.text_muted),
                                                )
                                                .fill(Color32::TRANSPARENT)
                                                .min_size(Vec2::splat(20.0)),
                                            )
                                            .on_hover_text("Hibernate Tab (0 MB RAM)")
                                            .clicked()
                                    {
                                        actions.push(AppAction::SleepTab(tab.id));
                                    }

                                    if tab.muted {
                                        ui.label(
                                            RichText::new(ic::SPEAKER_SLASH)
                                                .size(11.5)
                                                .color(pal.warning),
                                        );
                                    }
                                });
                            }

                            // Non-overlapping click rect stops cleanly before the right action buttons
                            let click_max_x = if cfg.vertical_tabs_collapsed {
                                row_rect.max.x
                            } else {
                                (row_rect.max.x - right_w - 8.0).max(row_rect.min.x + 18.0)
                            };
                            let click_rect = egui::Rect::from_min_max(
                                row_rect.min,
                                egui::pos2(click_max_x, row_rect.max.y),
                            );
                            let interact = ui.interact(
                                click_rect,
                                ui.scope_id().with(("vtab", tab.id)),
                                Sense::click(),
                            );
                            let is_hovered = ui.rect_contains_pointer(row_rect);
                            let bg = if is_focused {
                                pal.accent_soft
                            } else if is_visible {
                                pal.bg_elevated
                            } else if is_hovered {
                                pal.bg_hover
                            } else {
                                Color32::TRANSPARENT
                            };
                            let stroke = if is_focused {
                                Stroke::new(1.0, pal.accent)
                            } else if is_visible || is_hovered {
                                Stroke::new(1.0, pal.border)
                            } else {
                                Stroke::NONE
                            };
                            ui.painter()
                                .set(bg_shape_idx, egui::Shape::rect_filled(row_rect, radius, bg));
                            if stroke != Stroke::NONE {
                                ui.painter().rect_stroke(
                                    row_rect,
                                    radius,
                                    stroke,
                                    egui::StrokeKind::Inside,
                                );
                            }

                            if interact.clicked() {
                                actions.push(AppAction::ActivateTab(tab.id));
                            } else if interact.middle_clicked() {
                                actions.push(AppAction::CloseTab(tab.id));
                            }
                            interact.context_menu(|ui| {
                                if ui
                                    .button(format!("{} Reload", ic::ARROW_CLOCKWISE))
                                    .clicked()
                                {
                                    actions.push(AppAction::Reload(tab.id));
                                    ui.close();
                                }
                                if ui
                                    .button(format!(
                                        "{} {}",
                                        if tab.muted {
                                            ic::SPEAKER_HIGH
                                        } else {
                                            ic::SPEAKER_SLASH
                                        },
                                        if tab.muted { "Unmute" } else { "Mute" }
                                    ))
                                    .clicked()
                                {
                                    actions.push(AppAction::ToggleMute(tab.id));
                                    ui.close();
                                }
                                if ui
                                    .button(format!(
                                        "{} {}",
                                        ic::PUSH_PIN,
                                        if tab.pinned { "Unpin" } else { "Pin Tab" }
                                    ))
                                    .clicked()
                                {
                                    actions.push(AppAction::TogglePin(tab.id));
                                    ui.close();
                                }
                                if !tab.is_internal()
                                    && ui
                                        .button(format!("{} Hibernate Tab", ic::MOON_STARS))
                                        .clicked()
                                {
                                    actions.push(AppAction::SleepTab(tab.id));
                                    ui.close();
                                }
                                if ui.button(format!("{} DevTools", ic::CODE)).clicked() {
                                    actions.push(AppAction::OpenDevTools(tab.id));
                                    ui.close();
                                }
                                ui.separator();
                                if ui.button(format!("{} Close Tab", ic::X)).clicked() {
                                    actions.push(AppAction::CloseTab(tab.id));
                                    ui.close();
                                }
                            });
                        }
                    });
            });
        });

    if !cfg.vertical_tabs_collapsed {
        let new_w = resp.response.rect.width();
        if (new_w - cfg.vertical_tabs_width).abs() > 2.0 {
            cfg.vertical_tabs_width = new_w.clamp(165.0, 360.0);
        }
    }
}

fn render_horizontal_tabs(
    ui: &mut egui::Ui,
    cfg: &BrowserConfig,
    state: &BrowserState,
    pal: &Palette,
    multi_row: bool,
    actions: &mut Vec<AppAction>,
) {
    let ws_tabs: Vec<Tab> = state
        .tabs_in_workspace(&cfg.active_workspace_id)
        .into_iter()
        .cloned()
        .collect();

    egui::Panel::top("veloce_horizontal_tabs")
        .frame(
            Frame::NONE
                .fill(pal.bg_panel)
                .inner_margin(Margin::symmetric(8, 5))
                .stroke(Stroke::new(1.0, pal.border)),
        )
        .show(ui, |ui| {
            let draw_tab = |ui: &mut egui::Ui, tab: &Tab, actions: &mut Vec<AppAction>| {
                let is_focused = state.focused_tab_id() == Some(tab.id);
                let is_visible = state.is_tab_visible(tab.id);
                let sleeping = tab.sleep_state != TabSleepState::Awake;
                let bg = if is_focused {
                    pal.accent_soft
                } else if is_visible {
                    pal.bg_elevated
                } else {
                    pal.bg_base
                };
                let stroke = if is_focused {
                    Stroke::new(1.0, pal.accent)
                } else {
                    Stroke::new(1.0, pal.border)
                };
                let radius = CornerRadius::same(if cfg.rounded_tabs { 7 } else { 3 });

                let mut title = tab.display_title().to_string();
                if title.chars().count() > 20 {
                    title = title.chars().take(19).collect::<String>() + "…";
                }

                Frame::NONE
                    .fill(bg)
                    .stroke(stroke)
                    .corner_radius(radius)
                    .inner_margin(Margin::symmetric(8, 4))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 5.0;
                            ui.label(RichText::new(tab_glyph(tab)).size(12.5).color(
                                if is_focused {
                                    pal.accent
                                } else {
                                    pal.text_muted
                                },
                            ));
                            let t_resp = ui.add(
                                egui::Label::new(RichText::new(title).size(12.0).color(
                                    if sleeping {
                                        pal.text_muted
                                    } else {
                                        pal.text_primary
                                    },
                                ))
                                .sense(Sense::click()),
                            );
                            if t_resp.clicked() {
                                actions.push(AppAction::ActivateTab(tab.id));
                            } else if t_resp.middle_clicked() {
                                actions.push(AppAction::CloseTab(tab.id));
                            }
                            if cfg.show_tab_close_buttons
                                && ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new(ic::X).size(10.5).color(pal.text_muted),
                                        )
                                        .fill(Color32::TRANSPARENT)
                                        .min_size(Vec2::splat(16.0)),
                                    )
                                    .clicked()
                            {
                                actions.push(AppAction::CloseTab(tab.id));
                            }
                        });
                    });
            };

            if multi_row {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
                    for tab in &ws_tabs {
                        draw_tab(ui, tab, actions);
                    }
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(ic::PLUS).size(13.0).color(pal.text_primary),
                            )
                            .fill(pal.accent_soft)
                            .corner_radius(CornerRadius::same(7)),
                        )
                        .on_hover_text("New Tab (Ctrl+T)")
                        .clicked()
                    {
                        actions.push(AppAction::NewTab(None));
                    }
                });
            } else {
                ScrollArea::horizontal().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        for tab in &ws_tabs {
                            draw_tab(ui, tab, actions);
                        }
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(ic::PLUS).size(13.0).color(pal.text_primary),
                                )
                                .fill(pal.accent_soft)
                                .corner_radius(CornerRadius::same(7)),
                            )
                            .on_hover_text("New Tab (Ctrl+T)")
                            .clicked()
                        {
                            actions.push(AppAction::NewTab(None));
                        }
                    });
                });
            }
        });
}

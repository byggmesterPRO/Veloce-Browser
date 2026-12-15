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
                ui.add_space(4.0);
                ui.add(
                    egui::TextEdit::singleline(&mut state.tab_search_query)
                        .hint_text(format!("{} Filter tabs…", ic::MAGNIFYING_GLASS))
                        .desired_width(f32::INFINITY),
                );
            }

            ui.add_space(6.0);

            let ws_tabs: Vec<Tab> = state
                .tabs_in_workspace(&cfg.active_workspace_id)
                .into_iter()
                .cloned()
                .collect();

            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = if cfg.compact_mode { 3.0 } else { 5.0 };
                    for tab in &ws_tabs {
                        let is_visible = state.is_tab_visible(tab.id);
                        let is_focused = state.focused_tab_id() == Some(tab.id);
                        let sleeping = tab.sleep_state != TabSleepState::Awake;
                        let radius = CornerRadius::same(if cfg.rounded_tabs { 8 } else { 3 });

                        let bg = if is_focused {
                            pal.accent_soft
                        } else if is_visible {
                            pal.bg_elevated
                        } else {
                            Color32::TRANSPARENT
                        };
                        let stroke = if is_focused {
                            Stroke::new(1.0, pal.accent)
                        } else if is_visible {
                            Stroke::new(1.0, pal.border)
                        } else {
                            Stroke::NONE
                        };

                        let row_h = if cfg.compact_mode { 28.0 } else { 33.0 };
                        let frame = Frame::NONE
                            .fill(bg)
                            .stroke(stroke)
                            .corner_radius(radius)
                            .inner_margin(Margin::symmetric(7, 4));

                        let item_resp = frame.show(ui, |ui| {
                            ui.set_min_height(row_h - 8.0);
                            ui.horizontal_centered(|ui| {
                                let g_col = if sleeping {
                                    pal.text_muted
                                } else if is_focused {
                                    pal.accent
                                } else {
                                    pal.text_primary
                                };
                                ui.label(RichText::new(tab_glyph(tab)).size(14.0).color(g_col));

                                if !cfg.vertical_tabs_collapsed {
                                    let title_col = if sleeping {
                                        pal.text_muted
                                    } else {
                                        pal.text_primary
                                    };
                                    let mut title_text = tab.display_title().to_string();
                                    if title_text.chars().count() > 24 {
                                        title_text =
                                            title_text.chars().take(23).collect::<String>() + "…";
                                    }
                                    let label = ui.add(
                                        egui::Label::new(
                                            RichText::new(title_text).size(12.2).color(title_col),
                                        )
                                        .selectable(false),
                                    );
                                    if label.clicked() {
                                        actions.push(AppAction::ActivateTab(tab.id));
                                    }

                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if cfg.show_tab_close_buttons
                                            && ui
                                                .add(
                                                    egui::Button::new(
                                                        RichText::new(ic::X)
                                                            .size(11.0)
                                                            .color(pal.text_muted),
                                                    )
                                                    .fill(Color32::TRANSPARENT)
                                                    .min_size(Vec2::splat(18.0)),
                                                )
                                                .on_hover_text("Close Tab")
                                                .clicked()
                                        {
                                            actions.push(AppAction::CloseTab(tab.id));
                                        }

                                        if !tab.is_internal()
                                            && !is_visible
                                            && !sleeping
                                            && ui
                                                .add(
                                                    egui::Button::new(
                                                        RichText::new(ic::MOON)
                                                            .size(11.0)
                                                            .color(pal.text_muted),
                                                    )
                                                    .fill(Color32::TRANSPARENT)
                                                    .min_size(Vec2::splat(18.0)),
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
                            });
                        });

                        let interact = ui.interact(
                            item_resp.response.rect,
                            ui.scope_id().with(("vtab", tab.id)),
                            Sense::click(),
                        );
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

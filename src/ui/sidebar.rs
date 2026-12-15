use egui::{
    Align, Color32, CornerRadius, Frame, Layout, Margin, Rect, RichText, ScrollArea, Stroke, Vec2,
};
use egui_phosphor::regular as ic;

use crate::adblock_engine::AdBlocker;
use crate::browser_state::{BrowserState, SidebarMode};
use crate::config::{BrowserConfig, NoteEntry, SidebarSide};
use crate::theme::Palette;

use super::AppAction;

pub fn render_sidebar(
    ui: &mut egui::Ui,
    cfg: &mut BrowserConfig,
    state: &mut BrowserState,
    pal: &Palette,
    adblocker: &AdBlocker,
    actions: &mut Vec<AppAction>,
) -> Option<Rect> {
    if !cfg.sidebar_visible {
        return None;
    }

    let mut web_panel_rect: Option<Rect> = None;

    // 1. Slim icon rail (always visible while sidebar_visible is true)
    let rail_panel = match cfg.sidebar_side {
        SidebarSide::Left => egui::Panel::left("veloce_sidebar_rail"),
        SidebarSide::Right => egui::Panel::right("veloce_sidebar_rail"),
    };

    rail_panel
        .resizable(false)
        .exact_size(46.0)
        .frame(
            Frame::NONE
                .fill(pal.bg_base)
                .inner_margin(Margin::symmetric(7, 8))
                .stroke(Stroke::new(1.0, pal.border)),
        )
        .show(ui, |ui| {
            ui.with_layout(Layout::top_down(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.y = 7.0;

                let mut rail_btn = |glyph: &str, active: bool, tip: &str| {
                    let btn = egui::Button::new(RichText::new(glyph).size(15.5).color(if active {
                        pal.accent
                    } else {
                        pal.text_muted
                    }))
                    .fill(if active {
                        pal.accent_soft
                    } else {
                        Color32::TRANSPARENT
                    })
                    .stroke(if active {
                        Stroke::new(1.0, pal.accent)
                    } else {
                        Stroke::NONE
                    })
                    .min_size(Vec2::splat(28.0))
                    .corner_radius(CornerRadius::same(7));
                    ui.add(btn).on_hover_text(tip).clicked()
                };

                if rail_btn(
                    ic::BOOKMARK_SIMPLE,
                    state.sidebar_mode == SidebarMode::Bookmarks,
                    "Bookmarks",
                ) {
                    state.sidebar_mode = if state.sidebar_mode == SidebarMode::Bookmarks {
                        SidebarMode::Closed
                    } else {
                        SidebarMode::Bookmarks
                    };
                }
                if rail_btn(
                    ic::CLOCK_COUNTER_CLOCKWISE,
                    state.sidebar_mode == SidebarMode::History,
                    "History",
                ) {
                    state.sidebar_mode = if state.sidebar_mode == SidebarMode::History {
                        SidebarMode::Closed
                    } else {
                        SidebarMode::History
                    };
                }
                if rail_btn(
                    ic::NOTE_PENCIL,
                    state.sidebar_mode == SidebarMode::Notes,
                    "Veloce Notes",
                ) {
                    state.sidebar_mode = if state.sidebar_mode == SidebarMode::Notes {
                        SidebarMode::Closed
                    } else {
                        SidebarMode::Notes
                    };
                }
                if rail_btn(
                    ic::SHIELD_CHECK,
                    state.sidebar_mode == SidebarMode::Adblock,
                    "Adblock Live Log",
                ) {
                    state.sidebar_mode = if state.sidebar_mode == SidebarMode::Adblock {
                        SidebarMode::Closed
                    } else {
                        SidebarMode::Adblock
                    };
                }

                ui.separator();

                // Pinned Web Panels
                for (idx, wp) in cfg.web_panels.iter().enumerate() {
                    let active = state.sidebar_mode == SidebarMode::WebPanel(idx);
                    let btn = egui::Button::new(
                        RichText::new(&wp.badge)
                            .strong()
                            .size(12.5)
                            .color(if active { pal.accent } else { pal.text_primary }),
                    )
                    .fill(if active {
                        pal.accent_soft
                    } else {
                        pal.bg_elevated
                    })
                    .stroke(if active {
                        Stroke::new(1.0, pal.accent)
                    } else {
                        Stroke::new(1.0, pal.border)
                    })
                    .min_size(Vec2::splat(28.0))
                    .corner_radius(CornerRadius::same(8));
                    if ui
                        .add(btn)
                        .on_hover_text(format!("Web Panel: {}", wp.name))
                        .clicked()
                    {
                        if active {
                            state.sidebar_mode = SidebarMode::Closed;
                        } else {
                            state.sidebar_mode = SidebarMode::WebPanel(idx);
                            actions.push(AppAction::OpenWebPanel(idx));
                        }
                    }
                }

                // Bottom control inside bounded rail rect (never clips past edge)
                let rem = ui.available_size();
                if rem.y >= 32.0 {
                    ui.allocate_ui_with_layout(rem, Layout::bottom_up(Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(ic::ARROWS_LEFT_RIGHT)
                                        .size(14.0)
                                        .color(pal.text_muted),
                                )
                                .fill(Color32::TRANSPARENT)
                                .min_size(Vec2::splat(28.0))
                                .corner_radius(CornerRadius::same(7)),
                            )
                            .on_hover_text("Flip Sidebar Left / Right")
                            .clicked()
                        {
                            cfg.sidebar_side = match cfg.sidebar_side {
                                SidebarSide::Left => SidebarSide::Right,
                                SidebarSide::Right => SidebarSide::Left,
                            };
                            actions.push(AppAction::SaveConfig);
                        }
                    });
                }
            });
        });

    // 2. Expanded Drawer (when a sidebar tool or web panel is selected)
    if state.sidebar_mode != SidebarMode::Closed {
        let drawer_panel = match cfg.sidebar_side {
            SidebarSide::Left => egui::Panel::left("veloce_sidebar_drawer"),
            SidebarSide::Right => egui::Panel::right("veloce_sidebar_drawer"),
        };

        let resp = drawer_panel
            .resizable(true)
            .default_size(state.sidebar_width.clamp(220.0, 480.0))
            .min_size(220.0)
            .max_size(480.0)
            .frame(
                Frame::NONE
                    .fill(pal.bg_panel)
                    .inner_margin(Margin::same(10))
                    .stroke(Stroke::new(1.0, pal.border)),
            )
            .show(ui, |ui| match state.sidebar_mode {
                SidebarMode::Closed => {}
                SidebarMode::Bookmarks => {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("{} Bookmarks", ic::BOOKMARK_SIMPLE))
                                .strong()
                                .size(13.5),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.button(ic::X).clicked() {
                                state.sidebar_mode = SidebarMode::Closed;
                            }
                        });
                    });
                    ui.separator();
                    ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let mut remove_idx = None;
                            for (i, bm) in cfg.bookmarks.iter().enumerate() {
                                Frame::NONE
                                    .fill(pal.bg_elevated)
                                    .corner_radius(CornerRadius::same(7))
                                    .inner_margin(Margin::symmetric(8, 6))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            if ui
                                                .add(
                                                    egui::Label::new(
                                                        RichText::new(&bm.title)
                                                            .size(12.5)
                                                            .color(pal.text_primary),
                                                    )
                                                    .sense(egui::Sense::click()),
                                                )
                                                .on_hover_text(&bm.url)
                                                .clicked()
                                            {
                                                actions
                                                    .push(AppAction::NewTab(Some(bm.url.clone())));
                                            }
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    if ui
                                                        .add(
                                                            egui::Button::new(
                                                                RichText::new(ic::TRASH)
                                                                    .size(11.5)
                                                                    .color(pal.text_muted),
                                                            )
                                                            .fill(Color32::TRANSPARENT),
                                                        )
                                                        .clicked()
                                                    {
                                                        remove_idx = Some(i);
                                                    }
                                                },
                                            );
                                        });
                                        ui.label(
                                            RichText::new(&bm.url).size(10.5).color(pal.text_muted),
                                        );
                                    });
                                ui.add_space(4.0);
                            }
                            if let Some(i) = remove_idx {
                                cfg.bookmarks.remove(i);
                                actions.push(AppAction::SaveConfig);
                            }
                        });
                }
                SidebarMode::History => {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("{} History", ic::CLOCK_COUNTER_CLOCKWISE))
                                .strong()
                                .size(13.5),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.button(ic::X).clicked() {
                                state.sidebar_mode = SidebarMode::Closed;
                            }
                            if ui.button("Clear").clicked() {
                                cfg.history.clear();
                                actions.push(AppAction::SaveConfig);
                            }
                        });
                    });
                    ui.separator();
                    ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if cfg.history.is_empty() {
                                ui.label(
                                    RichText::new("No browsing history yet.").color(pal.text_muted),
                                );
                            }
                            for item in &cfg.history {
                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new(format!("{}\n{}", item.title, item.url))
                                                .size(11.5)
                                                .color(pal.text_primary),
                                        )
                                        .fill(pal.bg_elevated)
                                        .corner_radius(CornerRadius::same(7)),
                                    )
                                    .clicked()
                                {
                                    actions.push(AppAction::NewTab(Some(item.url.clone())));
                                }
                            }
                        });
                }
                SidebarMode::Notes => {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("{} Veloce Notes", ic::NOTE_PENCIL))
                                .strong()
                                .size(13.5),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.button(ic::X).clicked() {
                                state.sidebar_mode = SidebarMode::Closed;
                            }
                            if ui.button(format!("{} New", ic::PLUS)).clicked() {
                                let idx = cfg.notes.len() + 1;
                                cfg.notes.push(NoteEntry {
                                    id: format!("note-{idx}"),
                                    title: format!("Note {idx}"),
                                    content: String::new(),
                                    updated_at: crate::config::unix_timestamp(),
                                });
                                state.selected_note_idx = cfg.notes.len() - 1;
                                actions.push(AppAction::SaveConfig);
                            }
                        });
                    });
                    ui.separator();

                    if cfg.notes.is_empty() {
                        cfg.notes.push(NoteEntry {
                            id: "note-1".into(),
                            title: "Note 1".into(),
                            content: String::new(),
                            updated_at: 0,
                        });
                    }
                    if state.selected_note_idx >= cfg.notes.len() {
                        state.selected_note_idx = cfg.notes.len() - 1;
                    }

                    ui.horizontal_wrapped(|ui| {
                        for (i, n) in cfg.notes.iter().enumerate() {
                            let sel = i == state.selected_note_idx;
                            if ui
                                .selectable_label(sel, RichText::new(&n.title).size(11.5))
                                .clicked()
                            {
                                state.selected_note_idx = i;
                            }
                        }
                    });
                    ui.add_space(4.0);

                    let idx = state.selected_note_idx;
                    let mut changed = false;
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Title:").size(11.5).color(pal.text_muted));
                        if ui.text_edit_singleline(&mut cfg.notes[idx].title).changed() {
                            changed = true;
                        }
                    });
                    let avail_h = (ui.available_height() - 36.0).max(120.0);
                    ScrollArea::vertical().max_height(avail_h).show(ui, |ui| {
                        if ui
                            .add_sized(
                                [ui.available_width(), avail_h - 6.0],
                                egui::TextEdit::multiline(&mut cfg.notes[idx].content)
                                    .hint_text("Write notes, snippets, or links…"),
                            )
                            .changed()
                        {
                            changed = true;
                        }
                    });
                    if changed {
                        cfg.notes[idx].updated_at = crate::config::unix_timestamp();
                        actions.push(AppAction::SaveConfig);
                    }
                }
                SidebarMode::Adblock => {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} Shield ({})",
                                ic::SHIELD_CHECK,
                                adblocker.blocked_total
                            ))
                            .strong()
                            .size(13.5),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.button(ic::X).clicked() {
                                state.sidebar_mode = SidebarMode::Closed;
                            }
                        });
                    });
                    ui.separator();
                    let mut changed = false;
                    changed |= ui.checkbox(&mut cfg.adblock_enabled, "Block Ads").changed();
                    changed |= ui
                        .checkbox(&mut cfg.tracker_block_enabled, "Block Trackers")
                        .changed();
                    if changed {
                        actions.push(AppAction::RebuildAdblocker);
                        actions.push(AppAction::SaveConfig);
                    }
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new("Recently Blocked Requests:")
                            .size(11.5)
                            .color(pal.text_muted),
                    );
                    ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if adblocker.recent.is_empty() {
                                ui.label(
                                    RichText::new("No blocked requests yet.")
                                        .size(11.5)
                                        .color(pal.text_muted),
                                );
                            }
                            for ev in &adblocker.recent {
                                Frame::NONE
                                    .fill(pal.bg_elevated)
                                    .corner_radius(CornerRadius::same(6))
                                    .inner_margin(Margin::symmetric(8, 4))
                                    .show(ui, |ui| {
                                        ui.label(
                                            RichText::new(&ev.host).size(11.5).color(pal.danger),
                                        )
                                        .on_hover_text(&ev.url);
                                        ui.label(
                                            RichText::new(format!(
                                                "{} · on {}",
                                                ev.resource_type, ev.source_host
                                            ))
                                            .size(10.0)
                                            .color(pal.text_muted),
                                        );
                                    });
                                ui.add_space(3.0);
                            }
                        });
                }
                SidebarMode::WebPanel(idx) => {
                    if let Some(wp) = cfg.web_panels.get(idx).cloned() {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("{} {}", ic::SIDEBAR, wp.name))
                                    .strong()
                                    .size(13.0),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.button(ic::X).clicked() {
                                    state.sidebar_mode = SidebarMode::Closed;
                                }
                                if ui
                                    .button(ic::ARROW_SQUARE_OUT)
                                    .on_hover_text("Open in full tab")
                                    .clicked()
                                {
                                    actions.push(AppAction::NewTab(Some(wp.url.clone())));
                                }
                            });
                        });
                        ui.separator();
                        let rect = ui.available_rect_before_wrap();
                        if rect.width() > 40.0 && rect.height() > 40.0 {
                            web_panel_rect = Some(rect);
                        }
                    } else {
                        state.sidebar_mode = SidebarMode::Closed;
                    }
                }
            });

        state.sidebar_width = resp.response.rect.width().clamp(220.0, 480.0);
    }

    web_panel_rect
}

use egui::{
    Align, Color32, CornerRadius, Frame, Layout, Margin, RichText, ScrollArea, Stroke, Vec2,
};
use egui_phosphor::regular as ic;

use crate::adblock_engine::AdBlocker;
use crate::browser_state::{BrowserState, HubSection, Tab, TabSleepState};
use crate::config::{
    AppIconChoice, BrowserConfig, SearchEngine, SidebarSide, SplitLayout, TabLayout, ThemePreset,
    UrlBarPosition,
};
use crate::icon_manager::ActiveAppIcon;
use crate::theme::Palette;

use super::AppAction;

#[allow(clippy::too_many_arguments)]
pub fn render_internal_pane(
    ui: &mut egui::Ui,
    tab: &Tab,
    cfg: &mut BrowserConfig,
    state: &mut BrowserState,
    pal: &Palette,
    icon: Option<&ActiveAppIcon>,
    adblocker: &AdBlocker,
    actions: &mut Vec<AppAction>,
) {
    Frame::NONE
        .fill(pal.bg_base)
        .inner_margin(Margin::same(16))
        .show(ui, |ui| {
            if tab.url == "veloce://hub" {
                render_hub(ui, cfg, state, pal, icon, adblocker, actions);
            } else {
                render_new_tab(ui, tab.id, cfg, state, pal, icon, adblocker, actions);
            }
        });
}

#[allow(clippy::too_many_arguments)]
fn render_new_tab(
    ui: &mut egui::Ui,
    tab_id: u64,
    cfg: &BrowserConfig,
    state: &mut BrowserState,
    pal: &Palette,
    icon: Option<&ActiveAppIcon>,
    adblocker: &AdBlocker,
    actions: &mut Vec<AppAction>,
) {
    let ws = cfg.active_workspace();
    let ws_col = Color32::from_rgb(ws.color[0], ws.color[1], ws.color[2]);
    let (sleeping, total) = state.sleep_counts();

    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(28.0);
                if let Some(app_icon) = icon {
                    ui.add(
                        egui::Image::new(&app_icon.texture)
                            .fit_to_exact_size(Vec2::splat(72.0))
                            .corner_radius(CornerRadius::same(18)),
                    );
                    ui.add_space(10.0);
                }
                ui.label(
                    RichText::new(&cfg.app_title)
                        .strong()
                        .size(28.0)
                        .color(pal.text_primary),
                );
                ui.label(
                    RichText::new(format!(
                        "Workspace: {}  ·  {} Ads/Trackers Blocked  ·  {}/{} Tabs Hibernated",
                        ws.name, adblocker.blocked_total, sleeping, total
                    ))
                    .size(12.5)
                    .color(ws_col),
                );
                ui.add_space(22.0);

                // Search box
                let box_w = (ui.available_width() * 0.72).clamp(280.0, 620.0);
                let pill_h = 34.0;
                Frame::NONE
                    .fill(pal.bg_input)
                    .stroke(Stroke::new(1.0, pal.border))
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(Margin::symmetric(14, 5))
                    .show(ui, |ui| {
                        let inner_w = (box_w - 28.0).max(200.0);
                        ui.allocate_ui_with_layout(
                            Vec2::new(inner_w, pill_h),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                ui.label(
                                    RichText::new(ic::MAGNIFYING_GLASS)
                                        .size(16.0)
                                        .color(pal.text_muted),
                                );
                                let key = ui.scope_id().with(("newtab_search", tab_id));
                                let mut query =
                                    ui.data_mut(|d| d.get_temp::<String>(key).unwrap_or_default());
                                let edit_w = (ui.available_width() - 38.0).max(100.0);
                                let resp = ui.add_sized(
                                    [edit_w, pill_h],
                                    egui::TextEdit::singleline(&mut query)
                                        .frame(Frame::NONE)
                                        .align(egui::Align2::LEFT_CENTER)
                                        .hint_text(format!(
                                            "Search {} or enter URL…",
                                            cfg.search_engine.label()
                                        )),
                                );
                                let go_clicked = ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new(ic::ARROW_RIGHT).size(14.5).color(
                                                if query.trim().is_empty() {
                                                    pal.text_muted
                                                } else {
                                                    pal.text_primary
                                                },
                                            ),
                                        )
                                        .fill(pal.bg_elevated)
                                        .stroke(Stroke::new(1.0, pal.border))
                                        .min_size(Vec2::splat(28.0))
                                        .corner_radius(CornerRadius::same(9)),
                                    )
                                    .on_hover_text("Search / Navigate")
                                    .clicked();
                                let enter_pressed = (resp.lost_focus() || resp.has_focus())
                                    && ui.input(|i| i.key_pressed(egui::Key::Enter));
                                if (enter_pressed || go_clicked) && !query.trim().is_empty() {
                                    actions.push(AppAction::ActivateTab(tab_id));
                                    actions.push(AppAction::NavigateFocused(query.clone()));
                                    query.clear();
                                }
                                ui.data_mut(|d| d.insert_temp(key, query));
                            },
                        );
                    });

                ui.add_space(24.0);

                // Quick Links Grid
                let grid_w = (ui.available_width() * 0.8).clamp(260.0, 740.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(grid_w, 0.0),
                    Layout::top_down(Align::LEFT),
                    |ui| {
                        ui.label(
                            RichText::new("Speed Dial & Bookmarks")
                                .strong()
                                .size(13.5)
                                .color(pal.text_muted),
                        );
                        ui.add_space(8.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(10.0, 10.0);
                            for bm in &cfg.bookmarks {
                                let card = Frame::NONE
                                    .fill(pal.bg_panel)
                                    .stroke(Stroke::new(1.0, pal.border))
                                    .corner_radius(CornerRadius::same(11))
                                    .inner_margin(Margin::symmetric(14, 10));
                                let r = card.show(ui, |ui| {
                                    ui.set_min_width(120.0);
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(ic::GLOBE).size(15.0).color(pal.accent),
                                        );
                                        ui.label(
                                            RichText::new(&bm.title)
                                                .strong()
                                                .size(12.5)
                                                .color(pal.text_primary),
                                        );
                                    });
                                });
                                if ui
                                    .interact(
                                        r.response.rect,
                                        ui.scope_id().with(("sd", &bm.url)),
                                        egui::Sense::click(),
                                    )
                                    .on_hover_text(&bm.url)
                                    .clicked()
                                {
                                    actions.push(AppAction::ActivateTab(tab_id));
                                    actions.push(AppAction::NavigateFocused(bm.url.clone()));
                                }
                            }

                            // Hub shortcut card
                            let hub_r = Frame::NONE
                                .fill(pal.accent_soft)
                                .stroke(Stroke::new(1.0, pal.accent))
                                .corner_radius(CornerRadius::same(11))
                                .inner_margin(Margin::symmetric(14, 10))
                                .show(ui, |ui| {
                                    ui.set_min_width(120.0);
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(ic::SLIDERS_HORIZONTAL)
                                                .size(15.0)
                                                .color(pal.accent),
                                        );
                                        ui.label(
                                            RichText::new("Customize Hub")
                                                .strong()
                                                .size(12.5)
                                                .color(pal.text_primary),
                                        );
                                    });
                                });
                            if ui
                                .interact(
                                    hub_r.response.rect,
                                    ui.scope_id().with("sd_hub"),
                                    egui::Sense::click(),
                                )
                                .clicked()
                            {
                                actions.push(AppAction::OpenHub(HubSection::Layout));
                            }
                        });
                    },
                );
            });
        });
}

fn render_hub(
    ui: &mut egui::Ui,
    cfg: &mut BrowserConfig,
    state: &mut BrowserState,
    pal: &Palette,
    icon: Option<&ActiveAppIcon>,
    adblocker: &AdBlocker,
    actions: &mut Vec<AppAction>,
) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("{} Veloce Hub", ic::SLIDERS_HORIZONTAL))
                .strong()
                .size(20.0),
        );
        ui.label(
            RichText::new("Layout, Identity, Theme & Performance Center")
                .size(12.5)
                .color(pal.text_muted),
        );
    });
    ui.add_space(10.0);
    ui.separator();
    ui.add_space(8.0);

    let avail = ui.available_size();
    ui.horizontal(|ui| {
        // Left navigation inside Hub
        ui.allocate_ui_with_layout(
            Vec2::new(190.0, avail.y - 10.0),
            Layout::top_down(Align::Min),
            |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                for (sec, glyph, label) in [
                    (HubSection::Layout, ic::LAYOUT, "Design & Layout"),
                    (HubSection::ThemesCss, ic::PALETTE, "Themes & User CSS"),
                    (HubSection::IdentityIcon, ic::SPARKLE, "App Icon & Identity"),
                    (HubSection::Workspaces, ic::STACK, "Workspaces & Panels"),
                    (HubSection::Performance, ic::GAUGE, "RAM & Adblocker"),
                ] {
                    let active = state.hub_section == sec;
                    let btn = egui::Button::new(
                        RichText::new(format!("{glyph}  {label}"))
                            .size(13.0)
                            .color(if active { pal.text_primary } else { pal.text_muted }),
                    )
                    .fill(if active { pal.accent_soft } else { pal.bg_panel })
                    .stroke(Stroke::new(1.0, if active { pal.accent } else { pal.border }))
                    .min_size(Vec2::new(182.0, 34.0))
                    .corner_radius(CornerRadius::same(8));
                    if ui.add(btn).clicked() {
                        state.hub_section = sec;
                    }
                }
            },
        );

        ui.separator();

        // Right content area
        ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.set_min_width((ui.available_width() - 12.0).max(240.0));
            let mut changed = false;

            match state.hub_section {
                HubSection::Layout => {
                    hub_card(ui, pal, "Tab Bar Layout", |ui| {
                        ui.horizontal_wrapped(|ui| {
                            for (mode, label) in [
                                (TabLayout::Vertical, "Vertical Tabs (Sidebar)"),
                                (TabLayout::Horizontal, "Horizontal Tabs"),
                                (TabLayout::MultiRow, "Multi-Row Wrapping Tabs"),
                            ] {
                                if ui.selectable_label(cfg.tab_layout == mode, label).clicked() {
                                    cfg.tab_layout = mode;
                                    changed = true;
                                }
                            }
                        });
                        if cfg.tab_layout == TabLayout::Vertical {
                            changed |= ui.checkbox(&mut cfg.vertical_tabs_collapsed, "Compact Icon-Only Tab Rail").changed();
                        }
                        changed |= ui.checkbox(&mut cfg.show_tab_close_buttons, "Show close (X) buttons on tabs").changed();
                        changed |= ui.checkbox(&mut cfg.rounded_tabs, "Rounded window & tab corners").changed();
                    });

                    hub_card(ui, pal, "Address Bar, Sidebar & Split View", |ui| {
                        ui.horizontal(|ui| {
                            ui.label("Address Bar Position:");
                            if ui.selectable_label(cfg.url_bar_position == UrlBarPosition::Top, "Top").clicked() {
                                cfg.url_bar_position = UrlBarPosition::Top;
                                changed = true;
                            }
                            if ui.selectable_label(cfg.url_bar_position == UrlBarPosition::Bottom, "Bottom").clicked() {
                                cfg.url_bar_position = UrlBarPosition::Bottom;
                                changed = true;
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label("Sidebar Position:");
                            if ui.selectable_label(cfg.sidebar_side == SidebarSide::Left, "Left").clicked() {
                                cfg.sidebar_side = SidebarSide::Left;
                                changed = true;
                            }
                            if ui.selectable_label(cfg.sidebar_side == SidebarSide::Right, "Right").clicked() {
                                cfg.sidebar_side = SidebarSide::Right;
                                changed = true;
                            }
                        });
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Active Split View:");
                            for sp in [
                                SplitLayout::Single,
                                SplitLayout::TwoVertical,
                                SplitLayout::TwoHorizontal,
                                SplitLayout::ThreeLeftMain,
                                SplitLayout::FourGrid,
                            ] {
                                if ui.selectable_label(state.split_layout == sp, sp.label()).clicked() {
                                    actions.push(AppAction::SetSplitLayout(sp));
                                }
                            }
                        });
                        changed |= ui.checkbox(&mut cfg.compact_mode, "Compact Density Mode").changed();
                        ui.horizontal(|ui| {
                            ui.label("UI Zoom Scale:");
                            if ui.add(egui::Slider::new(&mut cfg.ui_scale, 0.85..=1.35).step_by(0.05)).changed() {
                                changed = true;
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label("Webpage Corner Framing Gap:");
                            if ui.add(egui::Slider::new(&mut cfg.webview_corner_gap, 0.0..=14.0).step_by(1.0)).changed() {
                                changed = true;
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label("Search Engine:");
                            egui::ComboBox::from_id_salt("search_engine_combo")
                                .selected_text(cfg.search_engine.label())
                                .show_ui(ui, |ui| {
                                    for se in SearchEngine::ALL {
                                        if ui.selectable_value(&mut cfg.search_engine, se, se.label()).changed() {
                                            changed = true;
                                        }
                                    }
                                });
                        });
                    });
                }

                HubSection::ThemesCss => {
                    hub_card(ui, pal, "Theme Preset & Colors", |ui| {
                        ui.horizontal_wrapped(|ui| {
                            for preset in ThemePreset::ALL {
                                if ui.selectable_label(cfg.theme_preset == preset, preset.label()).clicked() {
                                    cfg.theme_preset = preset;
                                    changed = true;
                                    actions.push(AppAction::ApplyTheme);
                                }
                            }
                        });
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.label("Accent Color:");
                            if ui.color_edit_button_srgb(&mut cfg.accent_color).changed() {
                                changed = true;
                                actions.push(AppAction::ApplyTheme);
                            }
                        });
                        if cfg.theme_preset == ThemePreset::Custom {
                            ui.horizontal(|ui| {
                                ui.label("Base:");
                                changed |= ui.color_edit_button_srgb(&mut cfg.custom_bg).changed();
                                ui.label("Panel:");
                                changed |= ui.color_edit_button_srgb(&mut cfg.custom_panel).changed();
                                ui.label("Text:");
                                changed |= ui.color_edit_button_srgb(&mut cfg.custom_text).changed();
                            });
                            if changed {
                                actions.push(AppAction::ApplyTheme);
                            }
                        }
                    });

                    hub_card(ui, pal, "Live Custom User CSS (Injected into Pages)", |ui| {
                        if ui.checkbox(&mut cfg.custom_css_enabled, "Enable Custom CSS Injection").changed() {
                            changed = true;
                            actions.push(AppAction::ApplyCustomCss);
                        }
                        ui.add_space(4.0);
                        ui.add_sized(
                            [ui.available_width(), 160.0],
                            egui::TextEdit::multiline(&mut cfg.custom_css).code_editor(),
                        );
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            if ui.button("Apply CSS to Open Tabs").clicked() {
                                cfg.custom_css_enabled = true;
                                changed = true;
                                actions.push(AppAction::ApplyCustomCss);
                            }
                            if ui.button("Preset: Rounded Media + Clean Scrollbars").clicked() {
                                cfg.custom_css = "img, video { border-radius: 10px !important; }\n::-webkit-scrollbar { width: 8px; }\n::-webkit-scrollbar-thumb { background: rgba(124, 92, 255, 0.55); border-radius: 99px; }\n".into();
                                cfg.custom_css_enabled = true;
                                changed = true;
                                actions.push(AppAction::ApplyCustomCss);
                            }
                        });
                    });
                }

                HubSection::IdentityIcon => {
                    hub_card(ui, pal, "Custom Browser Icon & Window Identity", |ui| {
                        ui.horizontal(|ui| {
                            if let Some(app_icon) = icon {
                                ui.add(
                                    egui::Image::new(&app_icon.texture)
                                        .fit_to_exact_size(Vec2::splat(56.0))
                                        .corner_radius(CornerRadius::same(12)),
                                );
                            }
                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    ui.label("Window / App Title:");
                                    if ui.text_edit_singleline(&mut cfg.app_title).changed() {
                                        changed = true;
                                        actions.push(AppAction::ApplyAppTitle);
                                    }
                                });
                                ui.label(
                                    RichText::new("Changes your live window icon, Windows taskbar icon, Alt+Tab badge, New Tab logo, and shortcut .ico.")
                                        .size(11.5)
                                        .color(pal.text_muted),
                                );
                            });
                        });

                        ui.add_space(8.0);
                        ui.horizontal_wrapped(|ui| {
                            for preset in [
                                AppIconChoice::VeloceViolet,
                                AppIconChoice::PhoenixOrange,
                                AppIconChoice::ObsidianMono,
                                AppIconChoice::CyberCyan,
                            ] {
                                let selected = cfg.app_icon == preset;
                                if ui.selectable_label(selected, preset.label()).clicked() {
                                    cfg.app_icon = preset;
                                    changed = true;
                                    actions.push(AppAction::ApplyAppIcon);
                                }
                            }
                        });

                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            if ui.button(format!("{} Choose Custom PNG / ICO / JPG…", ic::IMAGE)).clicked() {
                                if let Some(path) = rfd::FileDialog::new()
                                    .add_filter("Icon or Image", &["png", "ico", "jpg", "jpeg", "webp"])
                                    .pick_file()
                                {
                                    cfg.app_icon = AppIconChoice::CustomFile(path);
                                    changed = true;
                                    actions.push(AppAction::ApplyAppIcon);
                                }
                            }
                            if ui.button(format!("{} Apply Icon to Desktop & Start Menu Shortcuts", ic::APP_WINDOW)).clicked() {
                                actions.push(AppAction::UpdateShortcuts);
                            }
                        });
                    });
                }

                HubSection::Workspaces => {
                    hub_card(ui, pal, "Isolated Container Workspaces", |ui| {
                        ui.label(
                            RichText::new("Each Workspace runs in an isolated WebView2 profile (separate cookies, logins & sessions).")
                                .size(11.5)
                                .color(pal.text_muted),
                        );
                        ui.add_space(6.0);
                        let mut to_del = None;
                        let ws_count = cfg.workspaces.len();
                        for ws in &mut cfg.workspaces {
                            ui.horizontal(|ui| {
                                ui.color_edit_button_srgb(&mut ws.color);
                                changed |= ui.text_edit_singleline(&mut ws.name).changed();
                                ui.label(RichText::new(format!("Profile: {}", ws.profile_name)).size(11.0).color(pal.text_muted));
                                if ui.button("Switch").clicked() {
                                    actions.push(AppAction::SwitchWorkspace(ws.id.clone()));
                                }
                                if ws_count > 1 && ui.button(ic::TRASH).clicked() {
                                    to_del = Some(ws.id.clone());
                                }
                            });
                        }
                        if let Some(id) = to_del {
                            actions.push(AppAction::DeleteWorkspace(id));
                        }
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut state.new_workspace_name)
                                    .hint_text("New workspace name…"),
                            );
                            if ui.button(format!("{} Create Container Workspace", ic::PLUS)).clicked() && !state.new_workspace_name.trim().is_empty() {
                                let name = state.new_workspace_name.trim().to_string();
                                state.new_workspace_name.clear();
                                actions.push(AppAction::AddWorkspace(name));
                            }
                        });
                    });

                    hub_card(ui, pal, "Sidebar Web Panels", |ui| {
                        let mut del_wp = None;
                        for (i, wp) in cfg.web_panels.iter().enumerate() {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(&wp.name).strong());
                                ui.label(RichText::new(&wp.url).size(11.5).color(pal.text_muted));
                                if ui.button(ic::TRASH).clicked() {
                                    del_wp = Some(i);
                                }
                            });
                        }
                        if let Some(i) = del_wp {
                            actions.push(AppAction::RemoveWebPanel(i));
                        }
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.add(egui::TextEdit::singleline(&mut state.new_panel_name).hint_text("Name (e.g. ChatGPT)").desired_width(140.0));
                            ui.add(egui::TextEdit::singleline(&mut state.new_panel_url).hint_text("https://…").desired_width(220.0));
                            if ui.button(format!("{} Add Panel", ic::PLUS)).clicked()
                                && !state.new_panel_name.trim().is_empty()
                                && !state.new_panel_url.trim().is_empty()
                            {
                                let n = state.new_panel_name.trim().to_string();
                                let u = state.new_panel_url.trim().to_string();
                                state.new_panel_name.clear();
                                state.new_panel_url.clear();
                                actions.push(AppAction::AddWebPanel(n, u));
                            }
                        });
                    });
                }

                HubSection::Performance => {
                    hub_card(ui, pal, "Zero-RAM Tab Hibernation & Resource Control", |ui| {
                        let (sleeping, total) = state.sleep_counts();
                        ui.label(format!("Currently hibernated tabs: {sleeping} / {total}"));
                        ui.horizontal(|ui| {
                            ui.label("Auto-hibernate inactive tabs after (minutes, 0 = off):");
                            let mut mins = cfg.auto_sleep_minutes as i32;
                            if ui.add(egui::DragValue::new(&mut mins).range(0..=120)).changed() {
                                cfg.auto_sleep_minutes = mins.max(0) as u32;
                                changed = true;
                            }
                        });
                        changed |= ui
                            .checkbox(
                                &mut cfg.hard_unload_on_sleep,
                                "Hard Unload on Sleep (destroys WebView2 process for 0 MB idle RAM; unchecked = Chromium TrySuspend)",
                            )
                            .changed();
                        if ui.button(format!("{} Hibernate All Background Tabs Now", ic::MOON_STARS)).clicked() {
                            actions.push(AppAction::HibernateInactive);
                        }
                    });

                    hub_card(ui, pal, "Native Rust Ad & Tracker Blocker (adblock-rust)", |ui| {
                        ui.label(format!("Total blocked this session: {}", adblocker.blocked_total));
                        let mut ab_changed = false;
                        ab_changed |= ui.checkbox(&mut cfg.adblock_enabled, "Block Ad Networks").changed();
                        ab_changed |= ui.checkbox(&mut cfg.tracker_block_enabled, "Block Trackers & Analytics").changed();
                        changed |= ui.checkbox(&mut cfg.strip_tracking_params, "Strip Tracking URL Params (utm_*, fbclid, gclid…)").changed();
                        ui.label(RichText::new("Custom Adblock Plus Filter Rules:").size(12.0).color(pal.text_muted));
                        ui.add_sized(
                            [ui.available_width(), 110.0],
                            egui::TextEdit::multiline(&mut cfg.custom_adblock_rules)
                                .code_editor()
                                .hint_text("||ads.example.com^\n@@||whitelist.example.com^"),
                        );
                        if ab_changed || ui.button("Rebuild Filter Engine").clicked() {
                            changed = true;
                            actions.push(AppAction::RebuildAdblocker);
                        }
                    });

                    hub_card(ui, pal, "Active Tabs Memory Status", |ui| {
                        for t in &state.tabs {
                            let st = match t.sleep_state {
                                TabSleepState::Awake => "Awake",
                                TabSleepState::Suspended => "Suspended (Low RAM)",
                                TabSleepState::Unloaded => "Unloaded (0 MB)",
                            };
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(t.display_title()).strong());
                                ui.label(RichText::new(format!("[{st}] · blocked: {}", t.blocked_on_tab)).size(11.5).color(pal.text_muted));
                            });
                        }
                    });
                }
            }

            if changed {
                actions.push(AppAction::SaveConfig);
            }
        });
    });
}

fn hub_card(ui: &mut egui::Ui, pal: &Palette, title: &str, content: impl FnOnce(&mut egui::Ui)) {
    Frame::NONE
        .fill(pal.bg_panel)
        .stroke(Stroke::new(1.0, pal.border))
        .corner_radius(CornerRadius::same(11))
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.set_min_width((ui.available_width() - 4.0).max(200.0));
            ui.label(
                RichText::new(title)
                    .strong()
                    .size(14.5)
                    .color(pal.text_primary),
            );
            ui.add_space(8.0);
            content(ui);
        });
    ui.add_space(10.0);
}

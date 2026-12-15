#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod adblock_engine;
mod browser_state;
mod config;
mod icon_manager;
mod theme;
mod ui;
mod webview_mgr;

use std::time::{Duration, Instant};

use eframe::egui;
use egui::{
    CornerRadius, FontDefinitions, Frame, Key, Modifiers, RichText, Stroke, ViewportCommand,
};
use egui_phosphor::regular as ic;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Dwm::{
    DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
    DwmSetWindowAttribute,
};

use browser_state::{BrowserState, TabSleepState, resolve_address_input};
use config::{BrowserConfig, SplitLayout, WebPanelItem, WorkspaceConfig};
use icon_manager::{ActiveAppIcon, apply_app_icon, create_or_update_shortcuts};
use theme::Palette;
use ui::AppAction;
use webview_mgr::{WebViewEvent, WebViewManager, compute_split_rects};

fn main() -> eframe::Result {
    let cfg = BrowserConfig::load();
    let app_title = cfg.app_title.clone();
    let icon_rgba = icon_manager::load_icon_rgba(&cfg.app_icon, 64);
    let viewport = egui::ViewportBuilder::default()
        .with_title(&app_title)
        .with_inner_size([1360.0, 860.0])
        .with_min_inner_size([720.0, 520.0])
        .with_decorations(!cfg.frameless_window)
        .with_icon(egui::IconData {
            rgba: icon_rgba.into_raw(),
            width: 64,
            height: 64,
        });

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        &app_title,
        options,
        Box::new(move |cc| Ok(Box::new(VeloceApp::new(cc, cfg)))),
    )
}

struct VeloceApp {
    cfg: BrowserConfig,
    state: BrowserState,
    pal: Palette,
    hwnd: Option<HWND>,
    wv_mgr: Option<WebViewManager>,
    app_icon: Option<ActiveAppIcon>,
    last_sleep_scan: Instant,
    focus_url_next: bool,
    dwm_dark_applied: Option<bool>,
}

impl VeloceApp {
    fn new(cc: &eframe::CreationContext<'_>, cfg: BrowserConfig) -> Self {
        let mut fonts = FontDefinitions::default();
        egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
        egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Fill);
        cc.egui_ctx.set_fonts(fonts);

        let pal = Palette::from_config(&cfg);
        pal.apply_to_ctx(
            &cc.egui_ctx,
            cfg.rounded_tabs,
            cfg.compact_mode,
            cfg.ui_scale,
        );

        let hwnd = extract_hwnd(cc);
        let app_icon = Some(apply_app_icon(&cc.egui_ctx, hwnd, &cfg.app_icon));
        let state = BrowserState::new(&cfg);
        let wv_mgr = hwnd.map(|h| WebViewManager::new(h, &cfg, &pal, cc.egui_ctx.clone()));

        let mut app = Self {
            cfg,
            state,
            pal,
            hwnd,
            wv_mgr,
            app_icon,
            last_sleep_scan: Instant::now(),
            focus_url_next: false,
            dwm_dark_applied: None,
        };
        app.sync_dwm_attributes();
        app
    }

    fn sync_dwm_attributes(&mut self) {
        if self.dwm_dark_applied == Some(self.pal.dark) {
            return;
        }
        let Some(hwnd) = self.hwnd else { return };
        unsafe {
            let dark: i32 = if self.pal.dark { 1 } else { 0 };
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE,
                &dark as *const _ as *const _,
                std::mem::size_of::<i32>() as u32,
            );
            let corner = DWMWCP_ROUND;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                &corner as *const _ as *const _,
                std::mem::size_of_val(&corner) as u32,
            );
        }
        self.dwm_dark_applied = Some(self.pal.dark);
    }

    fn process_webview_events(&mut self) {
        let Some(mgr) = &self.wv_mgr else { return };
        let drained: Vec<WebViewEvent> = mgr.events.borrow_mut().drain(..).collect();
        let mut config_dirty = false;

        for ev in drained {
            match ev {
                WebViewEvent::TitleChanged { tab_id, title } => {
                    if let Some(tab) = self.state.tab_mut(tab_id) {
                        tab.title = title.clone();
                        let u = tab.url.clone();
                        self.cfg.push_history(title, u);
                        config_dirty = true;
                    }
                }
                WebViewEvent::UrlChanged { tab_id, url } => {
                    let is_focused = self.state.focused_tab_id() == Some(tab_id);
                    if let Some(tab) = self.state.tab_mut(tab_id) {
                        tab.url = url.clone();
                    }
                    if is_focused {
                        self.state.sync_address_from_focused();
                    }
                }
                WebViewEvent::NavigationStarting { tab_id } => {
                    if let Some(tab) = self.state.tab_mut(tab_id) {
                        tab.loading = true;
                    }
                }
                WebViewEvent::NavigationCompleted {
                    tab_id,
                    can_back,
                    can_fwd,
                } => {
                    if let Some(tab) = self.state.tab_mut(tab_id) {
                        tab.loading = false;
                        tab.can_go_back = can_back;
                        tab.can_go_forward = can_fwd;
                        let title = tab.title.clone();
                        let url = tab.url.clone();
                        self.cfg.push_history(title, url);
                        config_dirty = true;
                    }
                }
                WebViewEvent::OpenNewTab { workspace_id, url } => {
                    let ws = if self.cfg.workspaces.iter().any(|w| w.id == workspace_id) {
                        workspace_id
                    } else {
                        self.cfg.active_workspace_id.clone()
                    };
                    self.state.open_and_focus_tab(&ws, url);
                }
                WebViewEvent::BlockedRequest { tab_id } => {
                    if let Some(tab) = self.state.tab_mut(tab_id) {
                        tab.blocked_on_tab = tab.blocked_on_tab.saturating_add(1);
                    }
                }
                WebViewEvent::Suspended { tab_id } => {
                    let visible = self.state.is_tab_visible(tab_id);
                    if let Some(tab) = self.state.tab_mut(tab_id) {
                        if !visible {
                            tab.sleep_state = TabSleepState::Suspended;
                        }
                    }
                }
            }
        }

        if config_dirty {
            self.cfg.save();
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context, actions: &mut Vec<AppAction>) {
        ctx.input_mut(|i| {
            if consume_key_once(i, Modifiers::CTRL, Key::T) {
                actions.push(AppAction::NewTab(None));
            }
            if consume_key_once(i, Modifiers::CTRL, Key::W) {
                if let Some(id) = self.state.focused_tab_id() {
                    actions.push(AppAction::CloseTab(id));
                }
            }
            if consume_key_once(i, Modifiers::CTRL, Key::L) {
                self.focus_url_next = true;
            }
            if consume_key_once(i, Modifiers::CTRL, Key::R)
                || consume_key_once(i, Modifiers::NONE, Key::F5)
            {
                if let Some(id) = self.state.focused_tab_id() {
                    actions.push(AppAction::Reload(id));
                }
            }
            if consume_key_once(i, Modifiers::CTRL, Key::B) {
                self.cfg.sidebar_visible = !self.cfg.sidebar_visible;
                actions.push(AppAction::SaveConfig);
            }
            if consume_key_once(i, Modifiers::CTRL | Modifiers::SHIFT, Key::H) {
                actions.push(AppAction::OpenHub(browser_state::HubSection::Layout));
            }
            if consume_key_once(i, Modifiers::NONE, Key::F12) {
                if let Some(id) = self.state.focused_tab_id() {
                    actions.push(AppAction::OpenDevTools(id));
                }
            }
            if consume_key_once(i, Modifiers::ALT, Key::ArrowLeft) {
                if let Some(id) = self.state.focused_tab_id() {
                    actions.push(AppAction::GoBack(id));
                }
            }
            if consume_key_once(i, Modifiers::ALT, Key::ArrowRight) {
                if let Some(id) = self.state.focused_tab_id() {
                    actions.push(AppAction::GoForward(id));
                }
            }
        });
    }

    fn run_auto_sleep(&mut self) {
        if self.cfg.auto_sleep_minutes == 0 {
            return;
        }
        if self.last_sleep_scan.elapsed() < Duration::from_secs(2) {
            return;
        }
        self.last_sleep_scan = Instant::now();
        let cutoff = Duration::from_secs(u64::from(self.cfg.auto_sleep_minutes) * 60);
        let visible = self.state.visible_tab_ids();
        let candidates: Vec<u64> = self
            .state
            .tabs
            .iter()
            .filter(|t| {
                !t.pinned
                    && !t.is_internal()
                    && t.sleep_state == TabSleepState::Awake
                    && !visible.contains(&t.id)
                    && t.last_active.elapsed() >= cutoff
            })
            .map(|t| t.id)
            .collect();

        if let Some(mgr) = &mut self.wv_mgr {
            let hard = self.cfg.hard_unload_on_sleep;
            for id in candidates {
                let new_state = mgr.sleep_tab(id, hard);
                if let Some(t) = self.state.tab_mut(id) {
                    t.sleep_state = new_state;
                }
            }
        }
    }

    fn apply_actions(&mut self, ctx: &egui::Context, actions: Vec<AppAction>) {
        let mut save = false;
        for act in actions {
            match act {
                AppAction::NavigateFocused(raw) => {
                    let url = resolve_address_input(&raw, self.cfg.search_engine);
                    self.state.address_has_focus = false;
                    if let Some(id) = self.state.focused_tab_id() {
                        let was_internal = self.state.tab(id).is_some_and(|t| t.is_internal());
                        if let Some(t) = self.state.tab_mut(id) {
                            t.url = url.clone();
                            t.sleep_state = TabSleepState::Awake;
                            t.last_active = Instant::now();
                            if url.starts_with("veloce://") {
                                t.title = if url == "veloce://hub" {
                                    "Veloce Hub".into()
                                } else {
                                    "New Tab".into()
                                };
                                t.loading = false;
                            }
                        }
                        self.state.sync_address_from_focused();
                        if url.starts_with("veloce://") {
                            if let Some(mgr) = &mut self.wv_mgr {
                                mgr.close_tab(id);
                            }
                        } else if !was_internal {
                            if let Some(mgr) = &mut self.wv_mgr {
                                mgr.navigate_tab(id, &url);
                            }
                        }
                    }
                }
                AppAction::NewTab(url_opt) => {
                    let ws = self.cfg.active_workspace_id.clone();
                    let url = url_opt.unwrap_or_else(|| self.cfg.homepage.clone());
                    self.state.open_and_focus_tab(&ws, url);
                }
                AppAction::CloseTab(id) => {
                    let ws = self.cfg.active_workspace_id.clone();
                    if let Some(mgr) = &mut self.wv_mgr {
                        mgr.close_tab(id);
                    }
                    self.state.close_tab(id, &ws);
                }
                AppAction::ActivateTab(id) => {
                    self.state.activate_tab(id);
                }
                AppAction::TogglePin(id) => {
                    if let Some(t) = self.state.tab_mut(id) {
                        t.pinned = !t.pinned;
                    }
                }
                AppAction::ToggleMute(id) => {
                    if let Some(t) = self.state.tab_mut(id) {
                        t.muted = !t.muted;
                        let m = t.muted;
                        if let Some(mgr) = &self.wv_mgr {
                            mgr.set_muted(id, m);
                        }
                    }
                }
                AppAction::SleepTab(id) => {
                    if !self.state.is_tab_visible(id) {
                        if let Some(mgr) = &mut self.wv_mgr {
                            let st = mgr.sleep_tab(id, self.cfg.hard_unload_on_sleep);
                            if let Some(t) = self.state.tab_mut(id) {
                                t.sleep_state = st;
                            }
                        }
                    }
                }
                AppAction::HibernateInactive => {
                    let visible = self.state.visible_tab_ids();
                    let ids: Vec<u64> = self
                        .state
                        .tabs
                        .iter()
                        .filter(|t| !t.is_internal() && !visible.contains(&t.id))
                        .map(|t| t.id)
                        .collect();
                    let count = ids.len();
                    if let Some(mgr) = &mut self.wv_mgr {
                        for id in ids {
                            let st = mgr.sleep_tab(id, self.cfg.hard_unload_on_sleep);
                            if let Some(t) = self.state.tab_mut(id) {
                                t.sleep_state = st;
                            }
                        }
                    }
                    self.state
                        .set_toast(format!("Hibernated {count} background tab(s)"));
                }
                AppAction::GoBack(id) => {
                    if let Some(mgr) = &self.wv_mgr {
                        mgr.go_back(id);
                    }
                }
                AppAction::GoForward(id) => {
                    if let Some(mgr) = &self.wv_mgr {
                        mgr.go_forward(id);
                    }
                }
                AppAction::Reload(id) => {
                    if let Some(mgr) = &self.wv_mgr {
                        mgr.reload(id);
                    }
                }
                AppAction::OpenDevTools(id) => {
                    if let Some(mgr) = &self.wv_mgr {
                        mgr.open_devtools(id);
                    }
                }
                AppAction::SwitchWorkspace(ws_id) => {
                    if self.cfg.workspaces.iter().any(|w| w.id == ws_id) {
                        self.cfg.active_workspace_id = ws_id.clone();
                        self.state.switch_workspace(&ws_id);
                        save = true;
                    }
                }
                AppAction::AddWorkspace(name) => {
                    let slug: String = name
                        .to_ascii_lowercase()
                        .chars()
                        .filter(|c| c.is_ascii_alphanumeric())
                        .collect();
                    let id = format!(
                        "ws-{}-{}",
                        if slug.is_empty() { "space" } else { &slug },
                        config::unix_timestamp() % 10000
                    );
                    let badge = name
                        .chars()
                        .next()
                        .unwrap_or('W')
                        .to_uppercase()
                        .to_string();
                    self.cfg.workspaces.push(WorkspaceConfig {
                        id: id.clone(),
                        name,
                        color: [168, 85, 247],
                        profile_name: id.clone(),
                        badge,
                    });
                    self.cfg.active_workspace_id = id.clone();
                    self.state.switch_workspace(&id);
                    save = true;
                }
                AppAction::DeleteWorkspace(ws_id) => {
                    if self.cfg.workspaces.len() > 1 {
                        self.cfg.workspaces.retain(|w| w.id != ws_id);
                        let removed_tabs: Vec<u64> = self
                            .state
                            .tabs
                            .iter()
                            .filter(|t| t.workspace_id == ws_id)
                            .map(|t| t.id)
                            .collect();
                        if let Some(mgr) = &mut self.wv_mgr {
                            for tid in &removed_tabs {
                                mgr.close_tab(*tid);
                            }
                        }
                        self.state.tabs.retain(|t| t.workspace_id != ws_id);
                        if self.cfg.active_workspace_id == ws_id {
                            let next_ws = self.cfg.workspaces[0].id.clone();
                            self.cfg.active_workspace_id = next_ws.clone();
                            self.state.switch_workspace(&next_ws);
                        }
                        save = true;
                    }
                }
                AppAction::SetSplitLayout(layout) => {
                    let ws = self.cfg.active_workspace_id.clone();
                    self.state.set_split_layout(layout, &ws);
                }
                AppAction::FocusPane(idx) => {
                    if idx < self.state.split_layout.pane_count() {
                        self.state.focused_pane = idx;
                        self.state.sync_address_from_focused();
                    }
                }
                AppAction::OpenHub(sec) => {
                    self.state.hub_section = sec;
                    let ws = self.cfg.active_workspace_id.clone();
                    self.state.open_hub(&ws);
                }
                AppAction::OpenWebPanel(idx) => {
                    if let (Some(wp), Some(mgr)) = (self.cfg.web_panels.get(idx), &mut self.wv_mgr)
                    {
                        let prof = self.cfg.active_workspace().profile_name.clone();
                        mgr.open_web_panel(idx, &wp.url, &prof);
                    }
                }
                AppAction::AddWebPanel(name, url) => {
                    let norm_url = if url.starts_with("http://") || url.starts_with("https://") {
                        url
                    } else {
                        format!("https://{url}")
                    };
                    let badge = name
                        .chars()
                        .next()
                        .unwrap_or('P')
                        .to_uppercase()
                        .to_string();
                    self.cfg.web_panels.push(WebPanelItem {
                        id: format!("wp-{}", config::unix_timestamp() % 10000),
                        name,
                        url: norm_url,
                        badge,
                    });
                    save = true;
                }
                AppAction::RemoveWebPanel(idx) => {
                    if idx < self.cfg.web_panels.len() {
                        self.cfg.web_panels.remove(idx);
                        save = true;
                    }
                }
                AppAction::ToggleBookmarkFocused => {
                    if let Some(tab) = self.state.focused_tab().cloned() {
                        if !tab.is_internal() {
                            if let Some(pos) =
                                self.cfg.bookmarks.iter().position(|b| b.url == tab.url)
                            {
                                self.cfg.bookmarks.remove(pos);
                                self.state.set_toast("Removed bookmark");
                            } else {
                                self.cfg.bookmarks.push(config::BookmarkItem {
                                    title: tab.display_title().to_string(),
                                    url: tab.url,
                                    workspace_id: None,
                                });
                                self.state.set_toast("Bookmarked page");
                            }
                            save = true;
                        }
                    }
                }
                AppAction::ApplyTheme => {
                    self.pal = Palette::from_config(&self.cfg);
                    self.pal.apply_to_ctx(
                        ctx,
                        self.cfg.rounded_tabs,
                        self.cfg.compact_mode,
                        self.cfg.ui_scale,
                    );
                    if let Some(mgr) = &mut self.wv_mgr {
                        mgr.apply_theme(&self.pal);
                    }
                    self.sync_dwm_attributes();
                }
                AppAction::ApplyCustomCss => {
                    if let Some(mgr) = &mut self.wv_mgr {
                        mgr.apply_custom_css(self.cfg.custom_css_enabled, &self.cfg.custom_css);
                    }
                    self.state.set_toast("Applied Custom CSS to tabs");
                }
                AppAction::RebuildAdblocker => {
                    if let Some(mgr) = &mut self.wv_mgr {
                        mgr.rebuild_adblocker(&self.cfg);
                    }
                    self.state.set_toast("Adblock filters updated");
                }
                AppAction::ApplyAppIcon => {
                    self.app_icon = Some(apply_app_icon(ctx, self.hwnd, &self.cfg.app_icon));
                    self.state.set_toast("Updated live App & Taskbar Icon");
                }
                AppAction::ApplyAppTitle => {
                    let title = if self.cfg.app_title.trim().is_empty() {
                        "Veloce".to_string()
                    } else {
                        self.cfg.app_title.clone()
                    };
                    ctx.send_viewport_cmd(ViewportCommand::Title(title));
                }
                AppAction::UpdateShortcuts => match create_or_update_shortcuts(&self.cfg.app_title)
                {
                    Ok(msg) => self.state.set_toast(msg),
                    Err(e) => self.state.set_toast(format!("Shortcut error: {e}")),
                },
                AppAction::SaveConfig => save = true,
                AppAction::MinimizeWindow => {
                    ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
                }
                AppAction::ToggleMaximizeWindow => {
                    let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                    ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
                }
                AppAction::CloseWindow => {
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
                AppAction::StartWindowDrag => {
                    ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                }
            }
        }
        if save {
            self.cfg.save();
        }
    }
}

impl eframe::App for VeloceApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.pal.apply_to_ctx(
            &ctx,
            self.cfg.rounded_tabs,
            self.cfg.compact_mode,
            self.cfg.ui_scale,
        );
        self.process_webview_events();
        self.run_auto_sleep();

        let mut actions = Vec::new();
        self.handle_shortcuts(&ctx, &mut actions);

        let blocked_total = self
            .wv_mgr
            .as_ref()
            .map(|m| m.adblocker.borrow().blocked_total)
            .unwrap_or(0);

        // 1. Custom Frameless Titlebar
        ui::titlebar::render_titlebar(
            ui,
            &self.cfg,
            &mut self.state,
            &self.pal,
            self.app_icon.as_ref(),
            blocked_total,
            &mut actions,
        );

        // 2. Tabs & URL Bar (order handles Top vs Bottom URL bar cleanly)
        let focus_req = std::mem::take(&mut self.focus_url_next);
        ui::tabs::render_tabs(ui, &mut self.cfg, &mut self.state, &self.pal, &mut actions);
        ui::navbar::render_navbar(
            ui,
            &mut self.cfg,
            &mut self.state,
            &self.pal,
            focus_req,
            &mut actions,
        );

        // 3. Dockable Sidebar + Optional Web Panel Rect
        let web_panel_rect = {
            let dummy_ab;
            let ab_ref = match &self.wv_mgr {
                Some(m) => m.adblocker.borrow(),
                None => {
                    dummy_ab = std::cell::RefCell::new(adblock_engine::AdBlocker::new(
                        self.cfg.adblock_enabled,
                        self.cfg.tracker_block_enabled,
                        "",
                    ));
                    dummy_ab.borrow()
                }
            };
            ui::sidebar::render_sidebar(
                ui,
                &mut self.cfg,
                &mut self.state,
                &self.pal,
                &ab_ref,
                &mut actions,
            )
        };

        // 4. Central Viewport (1..4 Split View Panes)
        let mut pane_webview_targets: Vec<(u64, String, String, egui::Rect, bool)> = Vec::new();
        let split_layout = self.state.split_layout;

        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(self.pal.bg_base))
            .show(ui, |ui| {
                let avail = ui.available_rect_before_wrap();
                let rects = compute_split_rects(avail, split_layout, self.cfg.webview_corner_gap);

                // Status toast strip at bottom of central viewport if active
                if let Some((msg, when)) = &self.state.status_toast {
                    if when.elapsed() < Duration::from_secs(4) {
                        ui.painter().text(
                            egui::pos2(avail.center().x, avail.max.y - 10.0),
                            egui::Align2::CENTER_BOTTOM,
                            msg,
                            egui::FontId::proportional(11.5),
                            self.pal.accent,
                        );
                    } else {
                        self.state.status_toast = None;
                    }
                }

                for (pane_idx, pane_rect) in rects.into_iter().enumerate() {
                    let Some(tab_id) = self.state.pane_tabs.get(pane_idx).copied().flatten() else {
                        continue;
                    };
                    let Some(tab) = self.state.tab(tab_id).cloned() else {
                        continue;
                    };
                    let is_focused = self.state.focused_pane == pane_idx;
                    let stroke = if split_layout != SplitLayout::Single && is_focused {
                        Stroke::new(1.5, self.pal.accent)
                    } else {
                        Stroke::new(1.0, self.pal.border)
                    };
                    let radius = CornerRadius::same(if self.cfg.rounded_tabs { 8 } else { 2 });

                    ui.painter().rect(
                        pane_rect,
                        radius,
                        self.pal.bg_base,
                        stroke,
                        egui::StrokeKind::Inside,
                    );

                    // Split header strip when multiple panes are active
                    let content_rect = if split_layout != SplitLayout::Single {
                        let header_rect = egui::Rect::from_min_size(
                            pane_rect.min + egui::vec2(2.0, 2.0),
                            egui::vec2((pane_rect.width() - 4.0).max(20.0), 24.0),
                        );
                        let mut h_ui = ui.new_child(
                            egui::UiBuilder::new()
                                .max_rect(header_rect)
                                .layout(egui::Layout::left_to_right(egui::Align::Center)),
                        );
                        h_ui.horizontal(|ui| {
                            ui.add_space(6.0);
                            if ui
                                .selectable_label(
                                    is_focused,
                                    RichText::new(format!(
                                        "{} {}",
                                        if is_focused {
                                            ic::CHECK_CIRCLE
                                        } else {
                                            ic::CIRCLE
                                        },
                                        tab.display_title()
                                    ))
                                    .size(11.5),
                                )
                                .clicked()
                            {
                                actions.push(AppAction::FocusPane(pane_idx));
                            }
                        });
                        egui::Rect::from_min_max(
                            egui::pos2(pane_rect.min.x + 2.0, pane_rect.min.y + 26.0),
                            pane_rect.max - egui::vec2(2.0, 2.0),
                        )
                    } else {
                        pane_rect.shrink(1.5)
                    };

                    if tab.is_internal() {
                        let mut p_ui = ui.new_child(egui::UiBuilder::new().max_rect(content_rect));
                        let dummy_ab;
                        let ab_ref = match &self.wv_mgr {
                            Some(m) => m.adblocker.borrow(),
                            None => {
                                dummy_ab = std::cell::RefCell::new(adblock_engine::AdBlocker::new(
                                    self.cfg.adblock_enabled,
                                    self.cfg.tracker_block_enabled,
                                    "",
                                ));
                                dummy_ab.borrow()
                            }
                        };
                        ui::pages::render_internal_pane(
                            &mut p_ui,
                            &tab,
                            &mut self.cfg,
                            &mut self.state,
                            &self.pal,
                            self.app_icon.as_ref(),
                            &ab_ref,
                            &mut actions,
                        );
                    } else {
                        let prof = self
                            .cfg
                            .workspaces
                            .iter()
                            .find(|w| w.id == tab.workspace_id)
                            .map(|w| w.profile_name.clone())
                            .unwrap_or_else(|| "ws-main".into());
                        pane_webview_targets.push((
                            tab.id,
                            tab.url.clone(),
                            prof,
                            content_rect,
                            false,
                        ));
                    }
                }
            });

        // 5. Apply any emitted UI actions BEFORE syncing WebView2 bounds
        if !actions.is_empty() {
            self.apply_actions(&ctx, actions);
        }

        // 6. Position/Create/Hide WebView2 controllers cleanly
        if let Some(mgr) = &mut self.wv_mgr {
            let ppp = ctx.pixels_per_point();
            let pane_refs: Vec<(u64, &str, &str, egui::Rect, bool)> = pane_webview_targets
                .iter()
                .map(|(id, u, p, r, int)| (*id, u.as_str(), p.as_str(), *r, *int))
                .collect();

            let wp_info = match (self.state.sidebar_mode, web_panel_rect) {
                (browser_state::SidebarMode::WebPanel(idx), Some(rect)) => {
                    self.cfg.web_panels.get(idx).map(|wp| {
                        (
                            idx,
                            wp.url.clone(),
                            self.cfg.active_workspace().profile_name.clone(),
                            rect,
                        )
                    })
                }
                _ => None,
            };
            let wp_ref = wp_info
                .as_ref()
                .map(|(idx, u, p, r)| (*idx, u.as_str(), p.as_str(), *r));

            mgr.sync_layout(ppp, &pane_refs, wp_ref);
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.cfg.save();
        self.wv_mgr = None;
        self.app_icon = None;
    }
}

fn extract_hwnd(cc: &eframe::CreationContext<'_>) -> Option<HWND> {
    let handle = cc.window_handle().ok()?;
    match handle.as_raw() {
        RawWindowHandle::Win32(h) => Some(HWND(h.hwnd.get() as *mut _)),
        _ => None,
    }
}

fn consume_key_once(i: &mut egui::InputState, mods: Modifiers, key: Key) -> bool {
    if let Some(idx) = i.events.iter().position(|e| {
        matches!(
            e,
            egui::Event::Key {
                key: k,
                pressed: true,
                repeat: false,
                modifiers,
                ..
            } if *k == key
                && modifiers.ctrl == mods.ctrl
                && modifiers.shift == mods.shift
                && modifiers.alt == mods.alt
        )
    }) {
        i.events.remove(idx);
        true
    } else {
        false
    }
}

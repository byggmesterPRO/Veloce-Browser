use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::*;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::System::Com::IStream;
use windows::core::{BOOL, HSTRING, Interface, PCWSTR, PWSTR, w};

use crate::adblock_engine::{AdBlocker, strip_tracking_query_params};
use crate::browser_state::TabSleepState;
use crate::config::{BrowserConfig, SplitLayout};
use crate::theme::Palette;

#[derive(Debug, Clone)]
pub enum WebViewEvent {
    TitleChanged {
        tab_id: u64,
        title: String,
    },
    UrlChanged {
        tab_id: u64,
        url: String,
    },
    NavigationCompleted {
        tab_id: u64,
        can_back: bool,
        can_fwd: bool,
    },
    NavigationStarting {
        tab_id: u64,
    },
    OpenNewTab {
        workspace_id: String,
        url: String,
    },
    BlockedRequest {
        tab_id: u64,
    },
    Suspended {
        tab_id: u64,
    },
}

enum CreateTarget {
    Tab {
        tab_id: u64,
        workspace_id: String,
        url: String,
    },
    WebPanel {
        panel_idx: usize,
        url: String,
    },
}

struct CreatedWebView {
    target: CreateTarget,
    controller: ICoreWebView2Controller,
}

struct LiveWebView {
    controller: ICoreWebView2Controller,
    webview: ICoreWebView2,
    last_bounds: Option<RECT>,
    visible: bool,
    current_url: Rc<RefCell<String>>,
    suspended: bool,
}

impl Drop for LiveWebView {
    fn drop(&mut self) {
        unsafe {
            let _ = self.controller.Close();
        }
    }
}

pub struct WebViewManager {
    hwnd: HWND,
    env: Option<ICoreWebView2Environment>,
    env_pending: bool,
    pending_env: Rc<RefCell<Option<ICoreWebView2Environment>>>,
    pending_created: Rc<RefCell<Vec<CreatedWebView>>>,
    tabs: HashMap<u64, LiveWebView>,
    creating_tabs: HashMap<u64, String>,
    panel_wv: Option<(usize, LiveWebView)>,
    creating_panel: Option<usize>,
    pub events: Rc<RefCell<VecDeque<WebViewEvent>>>,
    pub adblocker: Rc<RefCell<AdBlocker>>,
    pub strip_params: Rc<RefCell<bool>>,
    custom_css_enabled: bool,
    custom_css_raw: String,
    bg_color: COREWEBVIEW2_COLOR,
    repaint_ctx: egui::Context,
}

impl WebViewManager {
    pub fn new(hwnd: HWND, cfg: &BrowserConfig, pal: &Palette, repaint_ctx: egui::Context) -> Self {
        let ab = AdBlocker::new(
            cfg.adblock_enabled,
            cfg.tracker_block_enabled,
            &cfg.custom_adblock_rules,
        );
        Self {
            hwnd,
            env: None,
            env_pending: false,
            pending_env: Rc::new(RefCell::new(None)),
            pending_created: Rc::new(RefCell::new(Vec::new())),
            tabs: HashMap::new(),
            creating_tabs: HashMap::new(),
            panel_wv: None,
            creating_panel: None,
            events: Rc::new(RefCell::new(VecDeque::new())),
            adblocker: Rc::new(RefCell::new(ab)),
            strip_params: Rc::new(RefCell::new(cfg.strip_tracking_params)),
            custom_css_enabled: cfg.custom_css_enabled,
            custom_css_raw: cfg.custom_css.clone(),
            bg_color: palette_to_wv_color(pal),
            repaint_ctx,
        }
    }

    fn init_environment(&mut self) {
        if self.env.is_some() || self.env_pending {
            return;
        }
        self.env_pending = true;
        let user_data = BrowserConfig::webview_root_dir();
        let _ = std::fs::create_dir_all(&user_data);

        let user_data_h = HSTRING::from(user_data.as_os_str());
        let opts = ICoreWebView2EnvironmentOptions::from(CoreWebView2EnvironmentOptions::default());

        let pending_env = self.pending_env.clone();
        let ctx = self.repaint_ctx.clone();
        let res = unsafe {
            CreateCoreWebView2EnvironmentWithOptions(
                PCWSTR::null(),
                PCWSTR(user_data_h.as_ptr()),
                &opts,
                &CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(
                    move |err, env| {
                        if err.is_ok() {
                            if let Some(e) = env {
                                *pending_env.borrow_mut() = Some(e);
                                ctx.request_repaint();
                            }
                        }
                        Ok(())
                    },
                )),
            )
        };
        if res.is_err() {
            self.env_pending = false;
        }
    }

    pub fn poll_pending(&mut self) {
        if self.env.is_none() {
            if let Some(env) = self.pending_env.borrow_mut().take() {
                self.env = Some(env);
                self.env_pending = false;
            }
        }

        let created: Vec<CreatedWebView> = self.pending_created.borrow_mut().drain(..).collect();
        for item in created {
            match item.target {
                CreateTarget::Tab {
                    tab_id,
                    workspace_id,
                    url,
                } => {
                    self.creating_tabs.remove(&tab_id);
                    if let Some(live) =
                        self.setup_controller(item.controller, Some((tab_id, workspace_id)), &url)
                    {
                        self.tabs.insert(tab_id, live);
                    }
                }
                CreateTarget::WebPanel { panel_idx, url } => {
                    if self.creating_panel == Some(panel_idx) {
                        self.creating_panel = None;
                        if let Some(live) = self.setup_controller(item.controller, None, &url) {
                            self.panel_wv = Some((panel_idx, live));
                        }
                    } else {
                        unsafe {
                            let _ = item.controller.Close();
                        }
                    }
                }
            }
        }
    }

    fn setup_controller(
        &self,
        controller: ICoreWebView2Controller,
        tab_info: Option<(u64, String)>,
        initial_url: &str,
    ) -> Option<LiveWebView> {
        let webview = unsafe { controller.CoreWebView2().ok()? };
        unsafe {
            let _ = controller.SetIsVisible(false);
            if let Ok(c2) = controller.cast::<ICoreWebView2Controller2>() {
                let _ = c2.SetDefaultBackgroundColor(self.bg_color);
            }
            if let Ok(settings) = webview.Settings() {
                let _ = settings.SetIsStatusBarEnabled(false);
                let _ = settings.SetAreDefaultContextMenusEnabled(true);
                let _ = settings.SetAreDevToolsEnabled(true);
                let _ = settings.SetIsZoomControlEnabled(true);
            }
        }

        let current_url = Rc::new(RefCell::new(initial_url.to_string()));
        let tab_id = tab_info.as_ref().map(|(id, _)| *id);
        let workspace_id = tab_info
            .as_ref()
            .map(|(_, ws)| ws.clone())
            .unwrap_or_default();

        // 1. Ad & Tracker Blocking (WebResourceRequested)
        if let Some(env) = self.env.clone() {
            unsafe {
                let _ = webview
                    .AddWebResourceRequestedFilter(w!("*"), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL);
                let ab = self.adblocker.clone();
                let src_url_ref = current_url.clone();
                let events = self.events.clone();
                let ctx = self.repaint_ctx.clone();
                let mut token = 0i64;
                let _ = webview.add_WebResourceRequested(
                    &WebResourceRequestedEventHandler::create(Box::new(move |_wv, args| {
                        let Some(args) = args else { return Ok(()) };
                        let Ok(req) = args.Request() else {
                            return Ok(());
                        };
                        let mut uri_p = PWSTR::null();
                        if req.Uri(&mut uri_p).is_err() {
                            return Ok(());
                        }
                        let uri = take_pwstr(uri_p);
                        let mut rctx = COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL;
                        let _ = args.ResourceContext(&mut rctx);
                        let res_type = resource_context_str(rctx);
                        let src = src_url_ref.borrow().clone();

                        if ab.borrow_mut().should_block(&uri, &src, res_type) {
                            if let Ok(resp) = env.CreateWebResourceResponse(
                                None::<&IStream>,
                                403,
                                w!("Blocked"),
                                w!("Content-Type: text/plain\r\n"),
                            ) {
                                let _ = args.SetResponse(&resp);
                                if let Some(tid) = tab_id {
                                    events
                                        .borrow_mut()
                                        .push_back(WebViewEvent::BlockedRequest { tab_id: tid });
                                    ctx.request_repaint();
                                }
                            }
                        }
                        Ok(())
                    })),
                    &mut token,
                );
            }
        }

        // 2. NavigationStarting (strip tracking params + loading state)
        unsafe {
            let strip = self.strip_params.clone();
            let events = self.events.clone();
            let ctx = self.repaint_ctx.clone();
            let mut token = 0i64;
            let _ = webview.add_NavigationStarting(
                &NavigationStartingEventHandler::create(Box::new(move |wv, args| {
                    if let Some(args) = args {
                        let mut uri_p = PWSTR::null();
                        if args.Uri(&mut uri_p).is_ok() {
                            let uri = take_pwstr(uri_p);
                            if *strip.borrow() {
                                let clean = strip_tracking_query_params(&uri);
                                if clean != uri {
                                    let _ = args.SetCancel(true);
                                    if let Some(wv) = wv {
                                        let h = HSTRING::from(&clean);
                                        let _ = wv.Navigate(PCWSTR(h.as_ptr()));
                                    }
                                    return Ok(());
                                }
                            }
                        }
                    }
                    if let Some(tid) = tab_id {
                        events
                            .borrow_mut()
                            .push_back(WebViewEvent::NavigationStarting { tab_id: tid });
                        ctx.request_repaint();
                    }
                    Ok(())
                })),
                &mut token,
            );
        }

        // 3. SourceChanged (update URL bar immediately)
        unsafe {
            let cur_url = current_url.clone();
            let events = self.events.clone();
            let ctx = self.repaint_ctx.clone();
            let mut token = 0i64;
            let _ = webview.add_SourceChanged(
                &SourceChangedEventHandler::create(Box::new(move |wv, _args| {
                    if let Some(wv) = wv {
                        let mut src_p = PWSTR::null();
                        if wv.Source(&mut src_p).is_ok() {
                            let u = take_pwstr(src_p);
                            *cur_url.borrow_mut() = u.clone();
                            if let Some(tid) = tab_id {
                                events.borrow_mut().push_back(WebViewEvent::UrlChanged {
                                    tab_id: tid,
                                    url: u,
                                });
                                ctx.request_repaint();
                            }
                        }
                    }
                    Ok(())
                })),
                &mut token,
            );
        }

        // 4. DocumentTitleChanged
        unsafe {
            let events = self.events.clone();
            let ctx = self.repaint_ctx.clone();
            let mut token = 0i64;
            let _ = webview.add_DocumentTitleChanged(
                &DocumentTitleChangedEventHandler::create(Box::new(move |wv, _args| {
                    if let (Some(wv), Some(tid)) = (wv, tab_id) {
                        let mut title_p = PWSTR::null();
                        if wv.DocumentTitle(&mut title_p).is_ok() {
                            let title = take_pwstr(title_p);
                            events
                                .borrow_mut()
                                .push_back(WebViewEvent::TitleChanged { tab_id: tid, title });
                            ctx.request_repaint();
                        }
                    }
                    Ok(())
                })),
                &mut token,
            );
        }

        // 5. NavigationCompleted (back/forward state + finish loading)
        unsafe {
            let events = self.events.clone();
            let ctx = self.repaint_ctx.clone();
            let mut token = 0i64;
            let _ = webview.add_NavigationCompleted(
                &NavigationCompletedEventHandler::create(Box::new(move |wv, _args| {
                    if let (Some(wv), Some(tid)) = (wv, tab_id) {
                        let mut back = BOOL(0);
                        let mut fwd = BOOL(0);
                        let _ = wv.CanGoBack(&mut back);
                        let _ = wv.CanGoForward(&mut fwd);
                        events
                            .borrow_mut()
                            .push_back(WebViewEvent::NavigationCompleted {
                                tab_id: tid,
                                can_back: back.as_bool(),
                                can_fwd: fwd.as_bool(),
                            });
                        ctx.request_repaint();
                    }
                    Ok(())
                })),
                &mut token,
            );
        }

        // 6. NewWindowRequested -> open links in a new Veloce tab
        unsafe {
            let events = self.events.clone();
            let ctx = self.repaint_ctx.clone();
            let ws = workspace_id.clone();
            let mut token = 0i64;
            let _ = webview.add_NewWindowRequested(
                &NewWindowRequestedEventHandler::create(Box::new(move |_wv, args| {
                    if let Some(args) = args {
                        let mut uri_p = PWSTR::null();
                        if args.Uri(&mut uri_p).is_ok() {
                            let u = take_pwstr(uri_p);
                            if !u.is_empty() {
                                let _ = args.SetHandled(true);
                                let target_ws = if ws.is_empty() {
                                    "main".to_string()
                                } else {
                                    ws.clone()
                                };
                                events.borrow_mut().push_back(WebViewEvent::OpenNewTab {
                                    workspace_id: target_ws,
                                    url: u,
                                });
                                ctx.request_repaint();
                            }
                        }
                    }
                    Ok(())
                })),
                &mut token,
            );
        }

        // 7. Live User CSS on document created
        let css_script = build_css_injection_script(if self.custom_css_enabled {
            &self.custom_css_raw
        } else {
            ""
        });
        unsafe {
            let script_h = HSTRING::from(&css_script);
            let _ = webview.AddScriptToExecuteOnDocumentCreated(
                PCWSTR(script_h.as_ptr()),
                &AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(|_, _| {
                    Ok(())
                })),
            );
        }

        // 8. Navigate to initial URL
        if !initial_url.is_empty() && !initial_url.starts_with("veloce://") {
            let clean = if *self.strip_params.borrow() {
                strip_tracking_query_params(initial_url)
            } else {
                initial_url.to_string()
            };
            unsafe {
                let h = HSTRING::from(&clean);
                let _ = webview.Navigate(PCWSTR(h.as_ptr()));
            }
        }

        Some(LiveWebView {
            controller,
            webview,
            last_bounds: None,
            visible: false,
            current_url,
            suspended: false,
        })
    }

    fn spawn_controller(&self, target: CreateTarget, profile_name: &str) {
        let Some(env) = &self.env else { return };
        let pending_created = self.pending_created.clone();
        let ctx = self.repaint_ctx.clone();
        let mut target_opt = Some(target);

        let handler = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(
            move |err, controller| {
                if err.is_ok() {
                    if let (Some(ctrl), Some(target)) = (controller, target_opt.take()) {
                        pending_created.borrow_mut().push(CreatedWebView {
                            target,
                            controller: ctrl,
                        });
                        ctx.request_repaint();
                    }
                }
                Ok(())
            },
        ));

        unsafe {
            if let Ok(env10) = env.cast::<ICoreWebView2Environment10>() {
                if let Ok(opts) = env10.CreateCoreWebView2ControllerOptions() {
                    let prof = HSTRING::from(profile_name);
                    let _ = opts.SetProfileName(PCWSTR(prof.as_ptr()));
                    if env10
                        .CreateCoreWebView2ControllerWithOptions(self.hwnd, &opts, &handler)
                        .is_ok()
                    {
                        return;
                    }
                }
            }
            let _ = env.CreateCoreWebView2Controller(self.hwnd, &handler);
        }
    }

    pub fn navigate_tab(&mut self, tab_id: u64, url: &str) {
        let clean = if *self.strip_params.borrow() {
            strip_tracking_query_params(url)
        } else {
            url.to_string()
        };
        if let Some(live) = self.tabs.get_mut(&tab_id) {
            *live.current_url.borrow_mut() = clean.clone();
            if live.suspended {
                if let Ok(wv3) = live.webview.cast::<ICoreWebView2_3>() {
                    unsafe {
                        let _ = wv3.Resume();
                    }
                }
                live.suspended = false;
            }
            unsafe {
                let h = HSTRING::from(&clean);
                let _ = live.webview.Navigate(PCWSTR(h.as_ptr()));
            }
        }
    }

    pub fn go_back(&self, tab_id: u64) {
        if let Some(live) = self.tabs.get(&tab_id) {
            unsafe {
                let _ = live.webview.GoBack();
            }
        }
    }

    pub fn go_forward(&self, tab_id: u64) {
        if let Some(live) = self.tabs.get(&tab_id) {
            unsafe {
                let _ = live.webview.GoForward();
            }
        }
    }

    pub fn reload(&self, tab_id: u64) {
        if let Some(live) = self.tabs.get(&tab_id) {
            unsafe {
                let _ = live.webview.Reload();
            }
        }
    }

    pub fn open_devtools(&self, tab_id: u64) {
        if let Some(live) = self.tabs.get(&tab_id) {
            unsafe {
                let _ = live.webview.OpenDevToolsWindow();
            }
        }
    }

    pub fn set_muted(&self, tab_id: u64, muted: bool) {
        if let Some(live) = self.tabs.get(&tab_id) {
            if let Ok(wv8) = live.webview.cast::<ICoreWebView2_8>() {
                unsafe {
                    let _ = wv8.SetIsMuted(muted);
                }
            }
        }
    }

    pub fn sleep_tab(&mut self, tab_id: u64, hard_unload: bool) -> TabSleepState {
        if hard_unload {
            self.creating_tabs.remove(&tab_id);
            self.tabs.remove(&tab_id);
            return TabSleepState::Unloaded;
        }
        if let Some(live) = self.tabs.get_mut(&tab_id) {
            unsafe {
                let _ = live.controller.SetIsVisible(false);
            }
            live.visible = false;
            if !live.suspended {
                live.suspended = true;
                if let Ok(wv3) = live.webview.cast::<ICoreWebView2_3>() {
                    let events = self.events.clone();
                    let ctx = self.repaint_ctx.clone();
                    unsafe {
                        let _ = wv3.TrySuspend(&TrySuspendCompletedHandler::create(Box::new(
                            move |_err, ok| {
                                if ok {
                                    events
                                        .borrow_mut()
                                        .push_back(WebViewEvent::Suspended { tab_id });
                                    ctx.request_repaint();
                                }
                                Ok(())
                            },
                        )));
                    }
                }
            }
            return TabSleepState::Suspended;
        }
        TabSleepState::Unloaded
    }

    pub fn close_tab(&mut self, tab_id: u64) {
        self.creating_tabs.remove(&tab_id);
        self.tabs.remove(&tab_id);
    }

    pub fn open_web_panel(&mut self, panel_idx: usize, url: &str, profile_name: &str) {
        if let Some((idx, live)) = &mut self.panel_wv {
            if *idx == panel_idx {
                return;
            }
            let _ = live;
        }
        self.panel_wv = None;
        self.creating_panel = Some(panel_idx);
        self.spawn_controller(
            CreateTarget::WebPanel {
                panel_idx,
                url: url.to_string(),
            },
            profile_name,
        );
    }

    pub fn apply_theme(&mut self, pal: &Palette) {
        self.bg_color = palette_to_wv_color(pal);
        for live in self.tabs.values() {
            if let Ok(c2) = live.controller.cast::<ICoreWebView2Controller2>() {
                unsafe {
                    let _ = c2.SetDefaultBackgroundColor(self.bg_color);
                }
            }
        }
        if let Some((_, live)) = &self.panel_wv {
            if let Ok(c2) = live.controller.cast::<ICoreWebView2Controller2>() {
                unsafe {
                    let _ = c2.SetDefaultBackgroundColor(self.bg_color);
                }
            }
        }
    }

    pub fn apply_custom_css(&mut self, enabled: bool, css: &str) {
        self.custom_css_enabled = enabled;
        self.custom_css_raw = css.to_string();
        let js = build_css_injection_script(if enabled { css } else { "" });
        let js_h = HSTRING::from(&js);
        for live in self.tabs.values() {
            unsafe {
                let _ = live.webview.ExecuteScript(
                    PCWSTR(js_h.as_ptr()),
                    &ExecuteScriptCompletedHandler::create(Box::new(|_, _| Ok(()))),
                );
            }
        }
    }

    pub fn rebuild_adblocker(&mut self, cfg: &BrowserConfig) {
        self.adblocker.borrow_mut().rebuild(
            cfg.adblock_enabled,
            cfg.tracker_block_enabled,
            &cfg.custom_adblock_rules,
        );
        *self.strip_params.borrow_mut() = cfg.strip_tracking_params;
    }

    /// Synchronizes WebView2 child HWNDs with egui's exact pane rects and sidebar Web Panel rect.
    pub fn sync_layout(
        &mut self,
        ppp: f32,
        visible_panes: &[(u64, &str, &str, egui::Rect, bool)],
        web_panel: Option<(usize, &str, &str, egui::Rect)>,
    ) {
        self.poll_pending();

        let needs_webview = web_panel.is_some()
            || visible_panes.iter().any(|&(_, url, _, _, is_int)| {
                !is_int && !url.starts_with("veloce://") && !url.is_empty()
            });
        if needs_webview && self.env.is_none() {
            self.init_environment();
        }

        let mut visible_ids = Vec::with_capacity(visible_panes.len());
        for &(tab_id, url, profile_name, logical_rect, is_internal) in visible_panes {
            if is_internal || url.starts_with("veloce://") || url.is_empty() {
                continue;
            }
            visible_ids.push(tab_id);

            if let Some(live) = self.tabs.get_mut(&tab_id) {
                if live.suspended {
                    if let Ok(wv3) = live.webview.cast::<ICoreWebView2_3>() {
                        unsafe {
                            let _ = wv3.Resume();
                        }
                    }
                    live.suspended = false;
                }
                let phys = to_win32_rect(logical_rect, ppp);
                if live.last_bounds != Some(phys) {
                    unsafe {
                        let _ = live.controller.SetBounds(phys);
                    }
                    live.last_bounds = Some(phys);
                }
                if !live.visible {
                    unsafe {
                        let _ = live.controller.SetIsVisible(true);
                    }
                    live.visible = true;
                }
            } else if !self.creating_tabs.contains_key(&tab_id) && self.env.is_some() {
                self.creating_tabs.insert(tab_id, url.to_string());
                self.spawn_controller(
                    CreateTarget::Tab {
                        tab_id,
                        workspace_id: profile_name.to_string(),
                        url: url.to_string(),
                    },
                    profile_name,
                );
            }
        }

        // Hide any live tab WebViews that are not currently displayed in any split pane
        for (id, live) in &mut self.tabs {
            if !visible_ids.contains(id) && live.visible {
                unsafe {
                    let _ = live.controller.SetIsVisible(false);
                }
                live.visible = false;
            }
        }

        // Sync Sidebar Web Panel WebView
        if let Some((panel_idx, url, profile_name, logical_rect)) = web_panel {
            if let Some((cur_idx, live)) = &mut self.panel_wv {
                if *cur_idx == panel_idx {
                    let phys = to_win32_rect(logical_rect, ppp);
                    if live.last_bounds != Some(phys) {
                        unsafe {
                            let _ = live.controller.SetBounds(phys);
                        }
                        live.last_bounds = Some(phys);
                    }
                    if !live.visible {
                        unsafe {
                            let _ = live.controller.SetIsVisible(true);
                        }
                        live.visible = true;
                    }
                } else {
                    self.panel_wv = None;
                    self.creating_panel = Some(panel_idx);
                    self.spawn_controller(
                        CreateTarget::WebPanel {
                            panel_idx,
                            url: url.to_string(),
                        },
                        profile_name,
                    );
                }
            } else if self.creating_panel != Some(panel_idx) && self.env.is_some() {
                self.creating_panel = Some(panel_idx);
                self.spawn_controller(
                    CreateTarget::WebPanel {
                        panel_idx,
                        url: url.to_string(),
                    },
                    profile_name,
                );
            }
        } else if let Some((_, live)) = &mut self.panel_wv {
            if live.visible {
                unsafe {
                    let _ = live.controller.SetIsVisible(false);
                }
                live.visible = false;
            }
        }
    }
}

fn to_win32_rect(r: egui::Rect, ppp: f32) -> RECT {
    RECT {
        left: (r.min.x * ppp).round() as i32,
        top: (r.min.y * ppp).round() as i32,
        right: (r.max.x * ppp).round() as i32,
        bottom: (r.max.y * ppp).round() as i32,
    }
}

fn palette_to_wv_color(pal: &Palette) -> COREWEBVIEW2_COLOR {
    COREWEBVIEW2_COLOR {
        A: 255,
        R: pal.bg_base.r(),
        G: pal.bg_base.g(),
        B: pal.bg_base.b(),
    }
}

fn resource_context_str(ctx: COREWEBVIEW2_WEB_RESOURCE_CONTEXT) -> &'static str {
    match ctx {
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT => "document",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_STYLESHEET => "stylesheet",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE => "image",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_MEDIA => "media",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FONT => "font",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_SCRIPT => "script",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_XML_HTTP_REQUEST => "xmlhttprequest",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FETCH => "fetch",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_WEBSOCKET => "websocket",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_PING => "ping",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_CSP_VIOLATION_REPORT => "csp_report",
        _ => "other",
    }
}

fn build_css_injection_script(css: &str) -> String {
    let json_css = serde_json::to_string(css).unwrap_or_else(|_| "\"\"".to_string());
    format!(
        r#"(function(){{
  var css = {json_css};
  function apply() {{
    var root = document.head || document.documentElement;
    if (!root) return false;
    var el = document.getElementById('__veloce_user_css');
    if (!el) {{
      el = document.createElement('style');
      el.id = '__veloce_user_css';
      root.appendChild(el);
    }}
    el.textContent = css;
    return true;
  }}
  if (!apply()) {{
    document.addEventListener('DOMContentLoaded', apply, {{ once: true }});
  }}
}})();"#
    )
}

pub fn compute_split_rects(area: egui::Rect, layout: SplitLayout, gap: f32) -> Vec<egui::Rect> {
    let g = gap.max(0.0);
    let inner = area.shrink(g);
    match layout {
        SplitLayout::Single => vec![inner],
        SplitLayout::TwoVertical => {
            let half = (inner.width() - g) * 0.5;
            vec![
                egui::Rect::from_min_size(inner.min, egui::vec2(half, inner.height())),
                egui::Rect::from_min_size(
                    egui::pos2(inner.min.x + half + g, inner.min.y),
                    egui::vec2(half, inner.height()),
                ),
            ]
        }
        SplitLayout::TwoHorizontal => {
            let half = (inner.height() - g) * 0.5;
            vec![
                egui::Rect::from_min_size(inner.min, egui::vec2(inner.width(), half)),
                egui::Rect::from_min_size(
                    egui::pos2(inner.min.x, inner.min.y + half + g),
                    egui::vec2(inner.width(), half),
                ),
            ]
        }
        SplitLayout::ThreeLeftMain => {
            let hw = (inner.width() - g) * 0.5;
            let hh = (inner.height() - g) * 0.5;
            vec![
                egui::Rect::from_min_size(inner.min, egui::vec2(hw, inner.height())),
                egui::Rect::from_min_size(
                    egui::pos2(inner.min.x + hw + g, inner.min.y),
                    egui::vec2(hw, hh),
                ),
                egui::Rect::from_min_size(
                    egui::pos2(inner.min.x + hw + g, inner.min.y + hh + g),
                    egui::vec2(hw, hh),
                ),
            ]
        }
        SplitLayout::FourGrid => {
            let hw = (inner.width() - g) * 0.5;
            let hh = (inner.height() - g) * 0.5;
            vec![
                egui::Rect::from_min_size(inner.min, egui::vec2(hw, hh)),
                egui::Rect::from_min_size(
                    egui::pos2(inner.min.x + hw + g, inner.min.y),
                    egui::vec2(hw, hh),
                ),
                egui::Rect::from_min_size(
                    egui::pos2(inner.min.x, inner.min.y + hh + g),
                    egui::vec2(hw, hh),
                ),
                egui::Rect::from_min_size(
                    egui::pos2(inner.min.x + hw + g, inner.min.y + hh + g),
                    egui::vec2(hw, hh),
                ),
            ]
        }
    }
}

impl Drop for WebViewManager {
    fn drop(&mut self) {
        self.panel_wv = None;
        self.tabs.clear();
        self.creating_tabs.clear();
        self.creating_panel = None;
        self.pending_created.borrow_mut().clear();
        self.env = None;
        *self.pending_env.borrow_mut() = None;
    }
}

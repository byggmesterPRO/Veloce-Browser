use std::time::Instant;

use crate::config::{BrowserConfig, SearchEngine, SplitLayout};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabSleepState {
    Awake,
    Suspended,
    Unloaded,
}

#[derive(Debug, Clone)]
pub struct Tab {
    pub id: u64,
    pub workspace_id: String,
    pub url: String,
    pub title: String,
    pub pinned: bool,
    pub muted: bool,
    pub loading: bool,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub sleep_state: TabSleepState,
    pub last_active: Instant,
    pub blocked_on_tab: u64,
}

impl Tab {
    pub fn is_internal(&self) -> bool {
        self.url.starts_with("veloce://")
    }

    pub fn display_title(&self) -> &str {
        if !self.title.trim().is_empty() {
            &self.title
        } else if self.url == "veloce://newtab" {
            "New Tab"
        } else if self.url == "veloce://hub" {
            "Veloce Hub"
        } else if self.url.is_empty() {
            "New Tab"
        } else {
            &self.url
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarMode {
    Closed,
    Bookmarks,
    History,
    Notes,
    Adblock,
    WebPanel(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HubSection {
    Layout,
    ThemesCss,
    IdentityIcon,
    Workspaces,
    Performance,
}

pub struct BrowserState {
    next_id: u64,
    pub tabs: Vec<Tab>,
    pub split_layout: SplitLayout,
    /// Up to 4 tab IDs currently shown in panes (pane 0 is primary)
    pub pane_tabs: Vec<Option<u64>>,
    pub focused_pane: usize,
    pub sidebar_mode: SidebarMode,
    pub sidebar_width: f32,
    pub hub_section: HubSection,
    pub address_input: String,
    pub address_has_focus: bool,
    pub selected_note_idx: usize,
    pub tab_search_query: String,
    pub new_workspace_name: String,
    pub new_panel_name: String,
    pub new_panel_url: String,
    pub status_toast: Option<(String, Instant)>,
}

impl BrowserState {
    pub fn new(cfg: &BrowserConfig) -> Self {
        let mut s = Self {
            next_id: 1,
            tabs: Vec::new(),
            split_layout: SplitLayout::Single,
            pane_tabs: vec![None, None, None, None],
            focused_pane: 0,
            sidebar_mode: SidebarMode::Notes,
            sidebar_width: 280.0,
            hub_section: HubSection::Layout,
            address_input: String::new(),
            address_has_focus: false,
            selected_note_idx: 0,
            tab_search_query: String::new(),
            new_workspace_name: String::new(),
            new_panel_name: String::new(),
            new_panel_url: String::new(),
            status_toast: None,
        };
        let ws = cfg.active_workspace_id.clone();
        let initial_url = if cfg.homepage.trim().is_empty() {
            "veloce://newtab".to_string()
        } else {
            cfg.homepage.clone()
        };
        let id = s.create_tab(&ws, initial_url, false);
        s.pane_tabs[0] = Some(id);
        s.sync_address_from_focused();
        s
    }

    pub fn set_toast(&mut self, msg: impl Into<String>) {
        self.status_toast = Some((msg.into(), Instant::now()));
    }

    pub fn create_tab(&mut self, workspace_id: &str, url: String, pinned: bool) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        let title = match url.as_str() {
            "veloce://newtab" => "New Tab".to_string(),
            "veloce://hub" => "Veloce Hub".to_string(),
            _ => url.clone(),
        };
        self.tabs.push(Tab {
            id,
            workspace_id: workspace_id.to_string(),
            url,
            title,
            pinned,
            muted: false,
            loading: false,
            can_go_back: false,
            can_go_forward: false,
            sleep_state: TabSleepState::Awake,
            last_active: Instant::now(),
            blocked_on_tab: 0,
        });
        id
    }

    pub fn open_and_focus_tab(&mut self, workspace_id: &str, url: String) -> u64 {
        let id = self.create_tab(workspace_id, url, false);
        let pane = self.focused_pane.min(self.split_layout.pane_count() - 1);
        self.pane_tabs[pane] = Some(id);
        self.focused_pane = pane;
        if let Some(t) = self.tab_mut(id) {
            t.last_active = Instant::now();
            t.sleep_state = TabSleepState::Awake;
        }
        self.sync_address_from_focused();
        id
    }

    pub fn open_hub(&mut self, workspace_id: &str) {
        if let Some(existing) = self
            .tabs
            .iter()
            .find(|t| t.workspace_id == workspace_id && t.url == "veloce://hub")
            .map(|t| t.id)
        {
            self.activate_tab(existing);
            return;
        }
        self.open_and_focus_tab(workspace_id, "veloce://hub".to_string());
    }

    pub fn activate_tab(&mut self, tab_id: u64) {
        if let Some(existing_pane) = self.pane_tabs[..self.split_layout.pane_count()]
            .iter()
            .position(|&p| p == Some(tab_id))
        {
            self.focused_pane = existing_pane;
        } else {
            let pane = self.focused_pane.min(self.split_layout.pane_count() - 1);
            self.pane_tabs[pane] = Some(tab_id);
            self.focused_pane = pane;
        }
        if let Some(t) = self.tab_mut(tab_id) {
            t.last_active = Instant::now();
            t.sleep_state = TabSleepState::Awake;
        }
        self.sync_address_from_focused();
    }

    pub fn set_split_layout(&mut self, layout: SplitLayout, workspace_id: &str) {
        self.split_layout = layout;
        let needed = layout.pane_count();
        if self.focused_pane >= needed {
            self.focused_pane = 0;
        }
        // Populate empty panes with other tabs from this workspace or fresh New Tab
        for p in 0..needed {
            if self.pane_tabs[p].is_none()
                || !self.pane_tabs[p]
                    .and_then(|id| self.tab(id))
                    .is_some_and(|t| t.workspace_id == workspace_id)
            {
                let used: Vec<u64> = self.pane_tabs[..needed].iter().flatten().copied().collect();
                let candidate = self
                    .tabs
                    .iter()
                    .find(|t| t.workspace_id == workspace_id && !used.contains(&t.id))
                    .map(|t| t.id);
                let chosen = candidate.unwrap_or_else(|| {
                    self.create_tab(workspace_id, "veloce://newtab".to_string(), false)
                });
                self.pane_tabs[p] = Some(chosen);
            }
        }
        self.sync_address_from_focused();
    }

    pub fn switch_workspace(&mut self, workspace_id: &str) {
        let ws_tabs: Vec<u64> = self
            .tabs
            .iter()
            .filter(|t| t.workspace_id == workspace_id)
            .map(|t| t.id)
            .collect();
        if ws_tabs.is_empty() {
            let id = self.create_tab(workspace_id, "veloce://newtab".to_string(), false);
            self.pane_tabs = vec![Some(id), None, None, None];
            self.focused_pane = 0;
        } else {
            for (p, slot) in self.pane_tabs.iter_mut().take(4).enumerate() {
                *slot = ws_tabs.get(p).copied();
            }
            self.focused_pane = 0;
        }
        self.sync_address_from_focused();
    }

    pub fn close_tab(&mut self, tab_id: u64, workspace_id: &str) {
        let Some(pos) = self.tabs.iter().position(|t| t.id == tab_id) else {
            return;
        };
        self.tabs.remove(pos);

        // Ensure workspace keeps at least 1 tab
        let fallback = self
            .tabs
            .iter()
            .filter(|t| t.workspace_id == workspace_id)
            .nth(pos.saturating_sub(1))
            .or_else(|| self.tabs.iter().find(|t| t.workspace_id == workspace_id))
            .map(|t| t.id);

        let replacement = fallback
            .unwrap_or_else(|| self.create_tab(workspace_id, "veloce://newtab".to_string(), false));

        for slot in &mut self.pane_tabs {
            if *slot == Some(tab_id) {
                *slot = Some(replacement);
            }
        }
        self.sync_address_from_focused();
    }

    pub fn focused_tab_id(&self) -> Option<u64> {
        let pane = self.focused_pane.min(self.split_layout.pane_count() - 1);
        self.pane_tabs[pane]
    }

    pub fn focused_tab(&self) -> Option<&Tab> {
        self.focused_tab_id().and_then(|id| self.tab(id))
    }

    pub fn tab(&self, id: u64) -> Option<&Tab> {
        self.tabs.iter().find(|t| t.id == id)
    }

    pub fn tab_mut(&mut self, id: u64) -> Option<&mut Tab> {
        self.tabs.iter_mut().find(|t| t.id == id)
    }

    pub fn visible_tab_ids(&self) -> Vec<u64> {
        self.pane_tabs[..self.split_layout.pane_count()]
            .iter()
            .flatten()
            .copied()
            .collect()
    }

    pub fn is_tab_visible(&self, id: u64) -> bool {
        self.pane_tabs[..self.split_layout.pane_count()].contains(&Some(id))
    }

    pub fn sync_address_from_focused(&mut self) {
        if !self.address_has_focus {
            self.address_input = self
                .focused_tab()
                .map(|t| t.url.clone())
                .unwrap_or_default();
        }
    }

    pub fn tabs_in_workspace(&self, workspace_id: &str) -> Vec<&Tab> {
        let q = self.tab_search_query.trim().to_ascii_lowercase();
        self.tabs
            .iter()
            .filter(|t| t.workspace_id == workspace_id)
            .filter(|t| {
                q.is_empty()
                    || t.title.to_ascii_lowercase().contains(&q)
                    || t.url.to_ascii_lowercase().contains(&q)
            })
            .collect()
    }

    pub fn sleep_counts(&self) -> (usize, usize) {
        let sleeping = self
            .tabs
            .iter()
            .filter(|t| t.sleep_state != TabSleepState::Awake)
            .count();
        (sleeping, self.tabs.len())
    }
}

pub fn resolve_address_input(raw: &str, engine: SearchEngine) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return "veloce://newtab".to_string();
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower == "about:hub" || lower == "veloce://hub" || lower == "veloce://settings" {
        return "veloce://hub".to_string();
    }
    if lower == "about:newtab" || lower == "veloce://newtab" {
        return "veloce://newtab".to_string();
    }
    if lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("file://")
    {
        return trimmed.to_string();
    }
    if !trimmed.contains(' ') {
        if let Some((host, _)) = trimmed.split_once(':').or(Some((trimmed, ""))) {
            if host.eq_ignore_ascii_case("localhost") || host.contains('.') {
                return format!("https://{trimmed}");
            }
        }
    }
    engine.search_url(trimmed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_urls_and_searches() {
        assert_eq!(
            resolve_address_input("github.com", SearchEngine::DuckDuckGo),
            "https://github.com"
        );
        assert_eq!(
            resolve_address_input("localhost:3000", SearchEngine::DuckDuckGo),
            "https://localhost:3000"
        );
        assert_eq!(
            resolve_address_input("about:hub", SearchEngine::DuckDuckGo),
            "veloce://hub"
        );
        assert_eq!(
            resolve_address_input("rust browser engine", SearchEngine::DuckDuckGo),
            "https://duckduckgo.com/?q=rust+browser+engine"
        );
    }

    #[test]
    fn split_view_populates_panes_and_workspace_switch_isolates() {
        let cfg = BrowserConfig::default();
        let mut st = BrowserState::new(&cfg);
        st.set_split_layout(SplitLayout::FourGrid, "main");
        assert_eq!(st.visible_tab_ids().len(), 4);
        st.switch_workspace("work");
        assert_eq!(st.tabs_in_workspace("work").len(), 1);
        assert_ne!(st.focused_tab().unwrap().workspace_id, "main");
    }

    #[test]
    fn closing_tab_removes_it_and_activates_fallback() {
        let cfg = BrowserConfig::default();
        let mut st = BrowserState::new(&cfg);
        let t1 = st.focused_tab_id().unwrap();
        let t2 = st.open_and_focus_tab("main", "https://example.com".to_string());
        let t3 = st.open_and_focus_tab("main", "https://rust-lang.org".to_string());
        assert_eq!(st.tabs_in_workspace("main").len(), 3);
        st.close_tab(t2, "main");
        assert_eq!(st.tabs_in_workspace("main").len(), 2);
        assert!(st.tab(t2).is_none());
        assert_eq!(st.focused_tab_id(), Some(t3));
        st.close_tab(t3, "main");
        assert_eq!(st.focused_tab_id(), Some(t1));
    }
}

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TabLayout {
    Vertical,
    Horizontal,
    MultiRow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UrlBarPosition {
    Top,
    Bottom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SidebarSide {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SplitLayout {
    Single,
    TwoVertical,
    TwoHorizontal,
    ThreeLeftMain,
    FourGrid,
}

impl SplitLayout {
    pub fn pane_count(self) -> usize {
        match self {
            SplitLayout::Single => 1,
            SplitLayout::TwoVertical | SplitLayout::TwoHorizontal => 2,
            SplitLayout::ThreeLeftMain => 3,
            SplitLayout::FourGrid => 4,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            SplitLayout::Single => "Single",
            SplitLayout::TwoVertical => "2 Split (V)",
            SplitLayout::TwoHorizontal => "2 Split (H)",
            SplitLayout::ThreeLeftMain => "3 Split",
            SplitLayout::FourGrid => "4 Grid",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemePreset {
    #[serde(alias = "FloorpDark")]
    StealthDark,
    MidnightMica,
    ObsidianAmoled,
    CatppuccinMocha,
    TokyoNight,
    DawnLight,
    Custom,
}

impl ThemePreset {
    pub const ALL: [ThemePreset; 7] = [
        ThemePreset::StealthDark,
        ThemePreset::MidnightMica,
        ThemePreset::ObsidianAmoled,
        ThemePreset::CatppuccinMocha,
        ThemePreset::TokyoNight,
        ThemePreset::DawnLight,
        ThemePreset::Custom,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ThemePreset::StealthDark => "Stealth Dark",
            ThemePreset::MidnightMica => "Midnight Glass",
            ThemePreset::ObsidianAmoled => "Black & Grey",
            ThemePreset::CatppuccinMocha => "Catppuccin Mocha",
            ThemePreset::TokyoNight => "Tokyo Night",
            ThemePreset::DawnLight => "Dawn Light",
            ThemePreset::Custom => "Custom Colors",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AppIconChoice {
    VeloceViolet,
    PhoenixOrange,
    ObsidianMono,
    CyberCyan,
    CustomFile(PathBuf),
}

impl AppIconChoice {
    pub fn label(&self) -> String {
        match self {
            AppIconChoice::VeloceViolet => "Veloce Violet".into(),
            AppIconChoice::PhoenixOrange => "Ember Orange".into(),
            AppIconChoice::ObsidianMono => "Obsidian Black & Grey".into(),
            AppIconChoice::CyberCyan => "Cyber Cyan".into(),
            AppIconChoice::CustomFile(p) => format!(
                "Custom ({})",
                p.file_name().and_then(|n| n.to_str()).unwrap_or("icon")
            ),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SearchEngine {
    DuckDuckGo,
    Google,
    Brave,
    Startpage,
    Bing,
}

impl SearchEngine {
    pub const ALL: [SearchEngine; 5] = [
        SearchEngine::DuckDuckGo,
        SearchEngine::Google,
        SearchEngine::Brave,
        SearchEngine::Startpage,
        SearchEngine::Bing,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SearchEngine::DuckDuckGo => "DuckDuckGo",
            SearchEngine::Google => "Google",
            SearchEngine::Brave => "Brave Search",
            SearchEngine::Startpage => "Startpage",
            SearchEngine::Bing => "Bing",
        }
    }

    pub fn search_url(self, query: &str) -> String {
        let encoded: String = url::form_urlencoded::byte_serialize(query.as_bytes()).collect();
        match self {
            SearchEngine::DuckDuckGo => format!("https://duckduckgo.com/?q={encoded}"),
            SearchEngine::Google => format!("https://www.google.com/search?q={encoded}"),
            SearchEngine::Brave => format!("https://search.brave.com/search?q={encoded}"),
            SearchEngine::Startpage => {
                format!("https://www.startpage.com/sp/search?query={encoded}")
            }
            SearchEngine::Bing => format!("https://www.bing.com/search?q={encoded}"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceConfig {
    pub id: String,
    pub name: String,
    pub color: [u8; 3],
    pub profile_name: String,
    pub badge: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookmarkItem {
    pub title: String,
    pub url: String,
    pub workspace_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryItem {
    pub title: String,
    pub url: String,
    pub visited_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteEntry {
    pub id: String,
    pub title: String,
    pub content: String,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebPanelItem {
    pub id: String,
    pub name: String,
    pub url: String,
    pub badge: String,
}

fn default_legacy_version() -> u32 {
    0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct BrowserConfig {
    #[serde(default = "default_legacy_version")]
    pub config_version: u32,

    // Navigation & window layout
    pub tab_layout: TabLayout,
    pub url_bar_position: UrlBarPosition,
    pub sidebar_side: SidebarSide,
    pub sidebar_visible: bool,
    pub vertical_tabs_width: f32,
    pub vertical_tabs_collapsed: bool,
    pub compact_mode: bool,
    pub ui_scale: f32,
    pub webview_corner_gap: f32,
    pub rounded_tabs: bool,
    pub show_tab_close_buttons: bool,
    pub frameless_window: bool,

    // Theme & Custom CSS
    pub theme_preset: ThemePreset,
    pub accent_color: [u8; 3],
    pub custom_bg: [u8; 3],
    pub custom_panel: [u8; 3],
    pub custom_text: [u8; 3],
    pub custom_css_enabled: bool,
    pub custom_css: String,

    // Identity & App Icon customization
    pub app_title: String,
    pub app_icon: AppIconChoice,

    // Search & Navigation
    pub search_engine: SearchEngine,
    pub homepage: String,

    // Performance & Privacy
    pub adblock_enabled: bool,
    pub tracker_block_enabled: bool,
    pub custom_adblock_rules: String,
    pub auto_sleep_minutes: u32,
    pub hard_unload_on_sleep: bool,
    pub strip_tracking_params: bool,

    // Data
    pub workspaces: Vec<WorkspaceConfig>,
    pub active_workspace_id: String,
    pub bookmarks: Vec<BookmarkItem>,
    pub history: Vec<HistoryItem>,
    pub notes: Vec<NoteEntry>,
    pub web_panels: Vec<WebPanelItem>,
}

impl Default for BrowserConfig {
    fn default() -> Self {
        Self {
            config_version: 3,
            tab_layout: TabLayout::Vertical,
            url_bar_position: UrlBarPosition::Top,
            sidebar_side: SidebarSide::Right,
            sidebar_visible: true,
            vertical_tabs_width: 230.0,
            vertical_tabs_collapsed: false,
            compact_mode: false,
            ui_scale: 1.0,
            webview_corner_gap: 6.0,
            rounded_tabs: true,
            show_tab_close_buttons: true,
            frameless_window: true,

            theme_preset: ThemePreset::ObsidianAmoled,
            accent_color: [212, 212, 218],
            custom_bg: [8, 8, 10],
            custom_panel: [15, 15, 17],
            custom_text: [244, 244, 246],
            custom_css_enabled: false,
            custom_css: "/* Custom CSS injected into web pages */\n::-webkit-scrollbar { width: 8px; height: 8px; }\n::-webkit-scrollbar-thumb { background: rgba(180, 180, 190, 0.40); border-radius: 99px; }\n".into(),

            app_title: "Veloce".into(),
            app_icon: AppIconChoice::ObsidianMono,

            search_engine: SearchEngine::DuckDuckGo,
            homepage: "veloce://newtab".into(),

            adblock_enabled: true,
            tracker_block_enabled: true,
            custom_adblock_rules: String::new(),
            auto_sleep_minutes: 5,
            hard_unload_on_sleep: true,
            strip_tracking_params: true,

            workspaces: vec![
                WorkspaceConfig {
                    id: "main".into(),
                    name: "Personal".into(),
                    color: [212, 212, 218],
                    profile_name: "ws-main".into(),
                    badge: "P".into(),
                },
                WorkspaceConfig {
                    id: "work".into(),
                    name: "Work".into(),
                    color: [161, 161, 170],
                    profile_name: "ws-work".into(),
                    badge: "W".into(),
                },
                WorkspaceConfig {
                    id: "dev".into(),
                    name: "Dev Lab".into(),
                    color: [113, 113, 122],
                    profile_name: "ws-dev".into(),
                    badge: "D".into(),
                },
            ],
            active_workspace_id: "main".into(),
            bookmarks: vec![
                BookmarkItem {
                    title: "GitHub".into(),
                    url: "https://github.com".into(),
                    workspace_id: None,
                },
                BookmarkItem {
                    title: "DuckDuckGo".into(),
                    url: "https://duckduckgo.com".into(),
                    workspace_id: None,
                },
                BookmarkItem {
                    title: "YouTube".into(),
                    url: "https://www.youtube.com".into(),
                    workspace_id: None,
                },
                BookmarkItem {
                    title: "Wikipedia".into(),
                    url: "https://www.wikipedia.org".into(),
                    workspace_id: None,
                },
                BookmarkItem {
                    title: "Rust Docs".into(),
                    url: "https://doc.rust-lang.org".into(),
                    workspace_id: None,
                },
            ],
            history: Vec::new(),
            notes: vec![NoteEntry {
                id: "welcome".into(),
                title: "Scratchpad".into(),
                content: "Welcome to Veloce Notes!\n\n- Ctrl+T: New Tab\n- Ctrl+W: Close Tab\n- Ctrl+L: Focus Address Bar\n- Ctrl+Shift+H: Open Customization Hub\n- Ctrl+B: Toggle Sidebar".into(),
                updated_at: 0,
            }],
            web_panels: vec![
                WebPanelItem {
                    id: "ddg".into(),
                    name: "Quick Search".into(),
                    url: "https://duckduckgo.com".into(),
                    badge: "S".into(),
                },
                WebPanelItem {
                    id: "wiki".into(),
                    name: "Wikipedia".into(),
                    url: "https://en.m.wikipedia.org".into(),
                    badge: "W".into(),
                },
                WebPanelItem {
                    id: "github".into(),
                    name: "GitHub".into(),
                    url: "https://github.com".into(),
                    badge: "G".into(),
                },
            ],
        }
    }
}

impl BrowserConfig {
    pub fn data_dir() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Veloce")
    }

    pub fn config_path() -> PathBuf {
        Self::data_dir().join("config.toml")
    }

    pub fn webview_root_dir() -> PathBuf {
        dirs::data_local_dir()
            .unwrap_or_else(Self::data_dir)
            .join("Veloce")
            .join("Profiles")
    }

    pub fn from_toml_migrated(raw: &str) -> (Self, bool) {
        let mut cfg: Self = toml::from_str(raw).unwrap_or_default();
        if cfg.workspaces.is_empty() {
            cfg.workspaces = Self::default().workspaces;
        }
        if !cfg
            .workspaces
            .iter()
            .any(|w| w.id == cfg.active_workspace_id)
        {
            cfg.active_workspace_id = cfg.workspaces[0].id.clone();
        }
        let mut migrated = false;
        if cfg.config_version < 3 {
            let untouched_v1_palette = cfg.theme_preset == ThemePreset::StealthDark
                && cfg.accent_color == [124, 92, 255]
                && cfg.app_icon == AppIconChoice::VeloceViolet;
            if untouched_v1_palette {
                cfg.theme_preset = ThemePreset::ObsidianAmoled;
                cfg.accent_color = [212, 212, 218];
                cfg.custom_bg = [8, 8, 10];
                cfg.custom_panel = [15, 15, 17];
                cfg.custom_text = [244, 244, 246];
                cfg.app_icon = AppIconChoice::ObsidianMono;
                for ws in &mut cfg.workspaces {
                    if ws.id == "main" && ws.color == [124, 92, 255] {
                        ws.color = [212, 212, 218];
                    } else if ws.id == "work" && ws.color == [56, 189, 248] {
                        ws.color = [161, 161, 170];
                    } else if ws.id == "dev" && ws.color == [52, 211, 153] {
                        ws.color = [113, 113, 122];
                    }
                }
            }
            cfg.config_version = 3;
            migrated = true;
        }
        (cfg, migrated)
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        let Ok(raw) = std::fs::read_to_string(&path) else {
            return Self::default();
        };
        let (cfg, migrated) = Self::from_toml_migrated(&raw);
        if migrated {
            cfg.save();
        }
        cfg
    }

    pub fn save(&self) {
        let dir = Self::data_dir();
        if std::fs::create_dir_all(&dir).is_ok() {
            if let Ok(serialized) = toml::to_string_pretty(self) {
                let tmp = dir.join("config.toml.tmp");
                if std::fs::write(&tmp, serialized).is_ok() {
                    let _ = std::fs::rename(&tmp, Self::config_path());
                }
            }
        }
    }

    pub fn active_workspace(&self) -> &WorkspaceConfig {
        self.workspaces
            .iter()
            .find(|w| w.id == self.active_workspace_id)
            .unwrap_or(&self.workspaces[0])
    }

    pub fn push_history(&mut self, title: String, url: String) {
        if url.starts_with("veloce://") || url.is_empty() {
            return;
        }
        let now = unix_timestamp();
        if let Some(first) = self.history.first_mut() {
            if first.url == url {
                if !title.is_empty() {
                    first.title = title;
                }
                first.visited_at = now;
                return;
            }
        }
        self.history.insert(
            0,
            HistoryItem {
                title: if title.is_empty() { url.clone() } else { title },
                url,
                visited_at: now,
            },
        );
        self.history.truncate(400);
    }
}

pub fn unix_timestamp() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_v1_purple_defaults_to_black_and_grey() {
        let legacy = r#"
theme_preset = "FloorpDark"
accent_color = [124, 92, 255]
app_icon = "VeloceViolet"
"#;
        let (cfg, migrated) = BrowserConfig::from_toml_migrated(legacy);
        assert!(migrated);
        assert_eq!(cfg.config_version, 3);
        assert_eq!(cfg.theme_preset, ThemePreset::ObsidianAmoled);
        assert_eq!(cfg.accent_color, [212, 212, 218]);
        assert_eq!(cfg.app_icon, AppIconChoice::ObsidianMono);
    }

    #[test]
    fn preserves_custom_palette_on_migration() {
        let custom = r#"
theme_preset = "TokyoNight"
accent_color = [10, 200, 150]
app_icon = "CyberCyan"
"#;
        let (cfg, migrated) = BrowserConfig::from_toml_migrated(custom);
        assert!(migrated);
        assert_eq!(cfg.config_version, 3);
        assert_eq!(cfg.theme_preset, ThemePreset::TokyoNight);
        assert_eq!(cfg.accent_color, [10, 200, 150]);
        assert_eq!(cfg.app_icon, AppIconChoice::CyberCyan);
    }
}

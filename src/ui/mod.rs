pub mod navbar;
pub mod pages;
pub mod sidebar;
pub mod tabs;
pub mod titlebar;

use crate::browser_state::HubSection;
use crate::config::SplitLayout;

#[derive(Debug, Clone)]
pub enum AppAction {
    NavigateFocused(String),
    NewTab(Option<String>),
    CloseTab(u64),
    ActivateTab(u64),
    TogglePin(u64),
    ToggleMute(u64),
    SleepTab(u64),
    HibernateInactive,
    GoBack(u64),
    GoForward(u64),
    Reload(u64),
    OpenDevTools(u64),
    SwitchWorkspace(String),
    AddWorkspace(String),
    DeleteWorkspace(String),
    SetSplitLayout(SplitLayout),
    FocusPane(usize),
    OpenHub(HubSection),
    OpenWebPanel(usize),
    AddWebPanel(String, String),
    RemoveWebPanel(usize),
    ToggleBookmarkFocused,
    ApplyTheme,
    ApplyCustomCss,
    RebuildAdblocker,
    ApplyAppIcon,
    ApplyAppTitle,
    UpdateShortcuts,
    SaveConfig,
    MinimizeWindow,
    ToggleMaximizeWindow,
    CloseWindow,
    StartWindowDrag,
}

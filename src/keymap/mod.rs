//! Desktop Keymap & Command Registry foundation (`Bento` -> desktop apps).
//!
//! Supports named scopes (`Global`, `Page`, `Modal`), standard action IDs
//! (`app.settings`, `search.focus`, `app.refresh`, `navigation.back`,
//! `window.fullscreen` via non-reserved `Alt+Enter`), user rebinding,
//! duplicate conflict detection, reset-to-default, JSON persistence, recording
//! isolation, and `When::Auto` IME composition protection via NSH 0.9.0 `on_key_with`.

use serde::{Deserialize, Serialize};

mod bind;
mod registry;
mod shortcut;
mod store;

#[cfg(test)]
mod tests;

pub use bind::{DesktopKeymap, bind_desktop_keymap};
pub use registry::{KeymapRebindError, KeymapRegistry, PersistedKeymap};
pub use shortcut::{
    ShortcutValidationError, format_shortcut_label, shortcut_from_key_event,
    validate_desktop_shortcut,
};
pub use store::KeymapStore;

/// Canonical Bento desktop action identifiers (`BENTO_2_MOTION_PLAN.md` §00.5).
pub mod actions {
    pub const APP_SETTINGS: &str = "app.settings";
    pub const SEARCH_FOCUS: &str = "search.focus";
    pub const APP_REFRESH: &str = "app.refresh";
    pub const NAVIGATION_BACK: &str = "navigation.back";
    /// Uses non-reserved `alt+enter` instead of OS-reserved `F11` (which panics on Win/Linux/Android).
    pub const WINDOW_FULLSCREEN: &str = "window.fullscreen";
    pub const APP_COMMAND_PALETTE: &str = "app.command_palette";

    pub const READER_NEXT_PAGE: &str = "reader.next_page";
    pub const READER_PREVIOUS_PAGE: &str = "reader.previous_page";
    pub const READER_TOGGLE_HUD: &str = "reader.toggle_hud";
}

/// Logical activation scope for a desktop command binding.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", content = "name", rename_all = "snake_case")]
pub enum KeymapScope {
    /// Active across all desktop pages (lowest priority; shadowed by matching page/modal bindings).
    Global,
    /// Active only while the named page/view scope is mounted/selected.
    Page(String),
    /// Active only inside top-level dialogs/overlays (isolates underlying page/global shortcuts).
    Modal,
}

impl KeymapScope {
    /// Returns `true` when two scopes can both be active simultaneously and compete for a key.
    pub fn overlaps(&self, other: &Self) -> bool {
        self == other
            || matches!(
                (self, other),
                (Self::Global, Self::Page(_)) | (Self::Page(_), Self::Global)
            )
    }
}

/// Declarative descriptor for a bindable desktop command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeymapAction {
    pub id: String,
    pub scope: KeymapScope,
    pub title_zh: String,
    pub title_en: String,
    pub default_shortcut: Option<String>,
    /// When `true` (default), binds with [`When::Auto`](nsh_core::keymap::When::Auto) so text typing and IME composition are protected.
    pub ime_safe: bool,
}

impl KeymapAction {
    pub fn new(
        id: impl Into<String>,
        scope: KeymapScope,
        title_zh: impl Into<String>,
        title_en: impl Into<String>,
        default_shortcut: Option<&str>,
    ) -> Self {
        Self {
            id: id.into(),
            scope,
            title_zh: title_zh.into(),
            title_en: title_en.into(),
            default_shortcut: default_shortcut.map(|s| s.trim().to_ascii_lowercase()),
            ime_safe: true,
        }
    }

    pub fn with_ime_safe(mut self, ime_safe: bool) -> Self {
        self.ime_safe = ime_safe;
        self
    }
}

/// Default set of standard desktop commands recommended across Bento desktop apps.
pub fn standard_desktop_actions() -> Vec<KeymapAction> {
    vec![
        KeymapAction::new(
            actions::APP_SETTINGS,
            KeymapScope::Global,
            "打开设置",
            "Open Settings",
            Some("mod+,"),
        ),
        KeymapAction::new(
            actions::SEARCH_FOCUS,
            KeymapScope::Page("main".to_owned()),
            "聚焦搜索框",
            "Focus Search",
            Some("mod+f"),
        ),
        KeymapAction::new(
            actions::APP_REFRESH,
            KeymapScope::Global,
            "刷新当前数据",
            "Refresh View",
            Some("mod+r"),
        ),
        KeymapAction::new(
            actions::NAVIGATION_BACK,
            KeymapScope::Global,
            "返回上一页",
            "Navigate Back",
            Some("alt+left"),
        ),
        KeymapAction::new(
            actions::WINDOW_FULLSCREEN,
            KeymapScope::Global,
            "切换全屏",
            "Toggle Fullscreen",
            Some("alt+enter"),
        ),
    ]
}

//! Desktop Keymap & Command Registry foundation (`Bento` -> desktop apps).
//!
//! Supports named scopes (`Global`, `Page`, `Modal`), standard action IDs
//! (`app.settings`, `search.focus`, `app.refresh`, `navigation.back`,
//! `window.fullscreen` via non-reserved `Alt+Enter`), user rebinding,
//! duplicate conflict detection, reset-to-default, JSON persistence, recording
//! isolation, and `When::Auto` IME composition protection via NSH 0.9.0 `on_key_with`.

use std::collections::{BTreeMap, HashSet};
use std::fmt;

use nsh_core::keymap::{Keystroke, OverFocused, When, apple_keys};
use nsh_core::platform::Os;
use nsh_core::prelude::*;
use serde::{Deserialize, Serialize};

use crate::hotkey::current_os;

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
    /// When `true` (default), binds with [`When::Auto`] so text typing and IME composition are protected.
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

/// Validation failure returned by [`validate_desktop_shortcut`] without panicking.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShortcutValidationError {
    Empty,
    InvalidSyntax {
        shortcut: String,
        reason: String,
    },
    Reserved {
        shortcut: String,
        reason: &'static str,
    },
}

impl fmt::Display for ShortcutValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "shortcut cannot be empty"),
            Self::InvalidSyntax { shortcut, reason } => {
                write!(f, "invalid shortcut `{shortcut}`: {reason}")
            }
            Self::Reserved { shortcut, reason } => {
                write!(f, "reserved OS shortcut `{shortcut}` ({reason})")
            }
        }
    }
}

impl std::error::Error for ShortcutValidationError {}

/// Validates `raw` against `Keystroke::parse` and OS-reserved rules (`Keystroke::reserved`),
/// rejecting reserved strokes like `F11` (Win/Linux/Android) or `Cmd+Q` without panicking.
pub fn validate_desktop_shortcut(
    raw: &str,
    os: Os,
) -> Result<(String, Keystroke), ShortcutValidationError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(ShortcutValidationError::Empty);
    }
    let normalized = trimmed.to_ascii_lowercase();
    let parsed = Keystroke::parse(&normalized, os).map_err(|err| {
        ShortcutValidationError::InvalidSyntax {
            shortcut: trimmed.to_owned(),
            reason: err.to_string(),
        }
    })?;
    if let Some(reason) = parsed.reserved(os) {
        return Err(ShortcutValidationError::Reserved {
            shortcut: trimmed.to_owned(),
            reason,
        });
    }
    Ok((normalized, parsed))
}

/// Formats a shortcut string using NSH's platform conventions (`Ctrl+...` vs `⌘...`).
pub fn format_shortcut_label(raw: &str, os: Os) -> Option<String> {
    let (_, stroke) = validate_desktop_shortcut(raw, os).ok()?;
    Some(stroke.label(os, apple_keys(os, false)))
}

/// Converts a live [`KeyEvent`] into a normalized Bento shortcut string (e.g. `"mod+f"`,
/// `"alt+enter"`), ignoring standalone modifier presses, auto-repeats, and active IME
/// composition (`ISSUE-004`).
pub fn shortcut_from_key_event(ev: &KeyEvent, os: Os) -> Option<String> {
    if ev.repeat || ev.is_composing || ev.modifiers.alt_graph {
        return None;
    }
    let key_token = normalize_key_token(ev.key.as_str(), ev.code.as_str())?;
    let mut parts: Vec<&'static str> = Vec::with_capacity(5);
    let primary_mod = if os == Os::MacOs {
        ev.modifiers.cmd
    } else {
        ev.modifiers.ctrl
    };
    if primary_mod {
        parts.push("mod");
    }
    if os == Os::MacOs && ev.modifiers.ctrl {
        parts.push("ctrl");
    }
    if ev.modifiers.alt {
        parts.push("alt");
    }
    if ev.modifiers.shift {
        parts.push("shift");
    }
    if os != Os::MacOs && ev.modifiers.cmd {
        parts.push("super");
    }
    // Require at least one non-shift modifier or a function/navigation key so plain typing
    // isn't accidentally captured unless explicitly intended (function keys F1..F24 allowed bare).
    let is_fn_key = key_token.starts_with('f') && key_token[1..].parse::<u8>().is_ok();
    if parts.is_empty() && !is_fn_key {
        return None;
    }
    if !parts.is_empty() && parts.iter().all(|p| *p == "shift") {
        return None;
    }
    let joined = if parts.is_empty() {
        key_token
    } else {
        format!("{}+{}", parts.join("+"), key_token)
    };
    Some(joined)
}

fn normalize_key_token(key: &str, code: &str) -> Option<String> {
    let k = key.trim();
    match k {
        "" | "Unidentified" | "Control" | "Shift" | "Alt" | "Meta" | "Super" | "OS"
        | "AltGraph" | "CapsLock" | "NumLock" | "ScrollLock" => return None,
        _ => {}
    }
    let lower = k.to_ascii_lowercase();
    let mapped = match lower.as_str() {
        " " | "space" | "spacebar" => "space".to_owned(),
        "enter" | "return" => "enter".to_owned(),
        "escape" | "esc" => "escape".to_owned(),
        "tab" => "tab".to_owned(),
        "backspace" => "backspace".to_owned(),
        "delete" | "del" => "delete".to_owned(),
        "insert" => "insert".to_owned(),
        "arrowup" | "up" => "up".to_owned(),
        "arrowdown" | "down" => "down".to_owned(),
        "arrowleft" | "left" => "left".to_owned(),
        "arrowright" | "right" => "right".to_owned(),
        "home" => "home".to_owned(),
        "end" => "end".to_owned(),
        "pageup" => "pageup".to_owned(),
        "pagedown" => "pagedown".to_owned(),
        _ if lower.starts_with('f')
            && lower[1..]
                .parse::<u8>()
                .is_ok_and(|n| (1..=24).contains(&n)) =>
        {
            lower
        }
        _ => {
            // If Shift modified a symbol/letter (e.g. "F" or "?" from Shift+/), check `code` first
            // for physical key identity on US layout.
            if let Some(from_code) = token_from_code(code) {
                from_code
            } else if k.chars().count() == 1 {
                let ch = k.chars().next()?;
                if ch.is_ascii_graphic() {
                    ch.to_ascii_lowercase().to_string()
                } else {
                    return None;
                }
            } else {
                return None;
            }
        }
    };
    Some(mapped)
}

fn token_from_code(code: &str) -> Option<String> {
    if let Some(letter) = code.strip_prefix("Key")
        && letter.len() == 1
        && letter.bytes().all(|b| b.is_ascii_alphabetic())
    {
        return Some(letter.to_ascii_lowercase());
    }
    if let Some(digit) = code.strip_prefix("Digit")
        && digit.len() == 1
        && digit.bytes().all(|b| b.is_ascii_digit())
    {
        return Some(digit.to_owned());
    }
    Some(
        match code {
            "Comma" => ",",
            "Period" => ".",
            "Slash" => "/",
            "Semicolon" => ";",
            "Quote" => "'",
            "BracketLeft" => "[",
            "BracketRight" => "]",
            "Backslash" => "\\",
            "Minus" => "-",
            "Equal" => "=",
            "Backquote" => "`",
            _ => return None,
        }
        .to_owned(),
    )
}

/// Rebinding failure with structured conflict details.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeymapRebindError {
    UnknownAction(String),
    Validation(ShortcutValidationError),
    Conflict {
        action_id: String,
        existing_action_id: String,
        existing_title_zh: String,
        existing_title_en: String,
        normalized_shortcut: String,
    },
}

impl fmt::Display for KeymapRebindError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownAction(id) => write!(f, "unknown keymap action `{id}`"),
            Self::Validation(err) => err.fmt(f),
            Self::Conflict {
                existing_action_id,
                normalized_shortcut,
                ..
            } => write!(
                f,
                "shortcut `{normalized_shortcut}` conflicts with `{existing_action_id}`"
            ),
        }
    }
}

impl std::error::Error for KeymapRebindError {}

/// Serializable user override table (`None` = explicitly unbound, missing = default).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PersistedKeymap {
    #[serde(default)]
    pub overrides: BTreeMap<String, Option<String>>,
}

impl PersistedKeymap {
    pub fn to_json_string(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json_str(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }
}

/// Pure in-memory command/keymap registry supporting scopes, overrides, conflict checking,
/// resets, and JSON serialization.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeymapRegistry {
    actions: Vec<KeymapAction>,
    overrides: BTreeMap<String, Option<String>>,
}

impl KeymapRegistry {
    pub fn new(actions: Vec<KeymapAction>) -> Self {
        Self {
            actions,
            overrides: BTreeMap::new(),
        }
    }

    pub fn with_desktop_defaults() -> Self {
        Self::new(standard_desktop_actions())
    }

    pub fn actions(&self) -> &[KeymapAction] {
        &self.actions
    }

    pub fn action(&self, action_id: &str) -> Option<&KeymapAction> {
        self.actions.iter().find(|a| a.id == action_id)
    }

    /// Adds an app-specific action (or replaces its metadata if `id` already exists).
    pub fn register_action(&mut self, action: KeymapAction) {
        if let Some(slot) = self.actions.iter_mut().find(|a| a.id == action.id) {
            *slot = action;
        } else {
            self.actions.push(action);
        }
    }

    /// Active raw shortcut string for `action_id` after applying user overrides/unbindings.
    pub fn effective_shortcut(&self, action_id: &str) -> Option<&str> {
        if let Some(ov) = self.overrides.get(action_id) {
            return ov.as_deref();
        }
        self.action(action_id)
            .and_then(|a| a.default_shortcut.as_deref())
    }

    /// Platform-formatted label (`Ctrl+F`, `⌘F`, `Alt+Enter`, etc.) for UI menus/badges.
    pub fn display_label(&self, action_id: &str, os: Os) -> Option<String> {
        self.effective_shortcut(action_id)
            .and_then(|raw| format_shortcut_label(raw, os))
    }

    /// Exports only user overrides/unbindings for clean JSON persistence.
    pub fn to_persisted(&self) -> PersistedKeymap {
        PersistedKeymap {
            overrides: self.overrides.clone(),
        }
    }

    /// Applies persisted overrides, silently dropping unknown action IDs or invalid/reserved
    /// bindings so upgraded OS reservations (like `F11`) never crash startup.
    pub fn apply_persisted(&mut self, persisted: &PersistedKeymap, os: Os) {
        self.overrides.clear();
        let known: HashSet<String> = self.actions.iter().map(|a| a.id.clone()).collect();
        for (id, value) in &persisted.overrides {
            if !known.contains(id.as_str()) {
                continue;
            }
            match value {
                None => {
                    self.overrides.insert(id.clone(), None);
                }
                Some(raw) => {
                    if let Ok((norm, _)) = validate_desktop_shortcut(raw, os) {
                        self.set_normalized_override(id, Some(norm));
                    }
                }
            }
        }
    }

    /// Returns all actions in overlapping scopes that currently bind the same [`Keystroke`].
    pub fn conflicts_for(&self, action_id: &str, raw_shortcut: &str, os: Os) -> Vec<&KeymapAction> {
        let Some(target) = self.action(action_id) else {
            return Vec::new();
        };
        let Ok((_, target_stroke)) = validate_desktop_shortcut(raw_shortcut, os) else {
            return Vec::new();
        };
        self.actions
            .iter()
            .filter(|other| other.id != action_id && target.scope.overlaps(&other.scope))
            .filter(|other| {
                self.effective_shortcut(&other.id)
                    .and_then(|s| validate_desktop_shortcut(s, os).ok())
                    .is_some_and(|(_, stroke)| stroke == target_stroke)
            })
            .collect()
    }

    /// Validates `new_shortcut`, checks for overlapping-scope duplicate conflicts, and updates `action_id`.
    pub fn rebind(
        &mut self,
        action_id: &str,
        new_shortcut: &str,
        os: Os,
    ) -> Result<(), KeymapRebindError> {
        let Some(_) = self.action(action_id) else {
            return Err(KeymapRebindError::UnknownAction(action_id.to_owned()));
        };
        let (normalized, _) =
            validate_desktop_shortcut(new_shortcut, os).map_err(KeymapRebindError::Validation)?;
        if let Some(conflict) = self.conflicts_for(action_id, &normalized, os).first() {
            return Err(KeymapRebindError::Conflict {
                action_id: action_id.to_owned(),
                existing_action_id: conflict.id.clone(),
                existing_title_zh: conflict.title_zh.clone(),
                existing_title_en: conflict.title_en.clone(),
                normalized_shortcut: normalized,
            });
        }
        self.set_normalized_override(action_id, Some(normalized));
        Ok(())
    }

    /// Validates `new_shortcut`, unbinds any conflicting actions in overlapping scopes,
    /// binds `action_id`, and returns the displaced action IDs.
    pub fn rebind_replacing_conflicts(
        &mut self,
        action_id: &str,
        new_shortcut: &str,
        os: Os,
    ) -> Result<Vec<String>, KeymapRebindError> {
        if self.action(action_id).is_none() {
            return Err(KeymapRebindError::UnknownAction(action_id.to_owned()));
        }
        let (normalized, _) =
            validate_desktop_shortcut(new_shortcut, os).map_err(KeymapRebindError::Validation)?;
        let displaced: Vec<String> = self
            .conflicts_for(action_id, &normalized, os)
            .into_iter()
            .map(|a| a.id.clone())
            .collect();
        for other_id in &displaced {
            self.set_normalized_override(other_id, None);
        }
        self.set_normalized_override(action_id, Some(normalized));
        Ok(displaced)
    }

    /// Explicitly unbinds `action_id` (even if it has a default shortcut).
    pub fn unbind(&mut self, action_id: &str) -> Result<(), KeymapRebindError> {
        let Some(action) = self.action(action_id) else {
            return Err(KeymapRebindError::UnknownAction(action_id.to_owned()));
        };
        if action.default_shortcut.is_none() {
            self.overrides.remove(action_id);
        } else {
            self.overrides.insert(action_id.to_owned(), None);
        }
        Ok(())
    }

    /// Restores `action_id` to its default shortcut.
    pub fn reset_action(&mut self, action_id: &str) -> Result<(), KeymapRebindError> {
        if self.action(action_id).is_none() {
            return Err(KeymapRebindError::UnknownAction(action_id.to_owned()));
        }
        self.overrides.remove(action_id);
        Ok(())
    }

    /// Restores all actions to their default shortcuts.
    pub fn reset_all(&mut self) {
        self.overrides.clear();
    }

    fn set_normalized_override(&mut self, action_id: &str, value: Option<String>) {
        let default_norm = self
            .action(action_id)
            .and_then(|a| a.default_shortcut.as_deref());
        if value.as_deref() == default_norm {
            self.overrides.remove(action_id);
        } else {
            self.overrides.insert(action_id.to_owned(), value);
        }
    }
}

/// Reactive desktop keymap controller wrapping a [`KeymapRegistry`] + shortcut-recording
/// isolation state (with mutual exclusion across multiple recorder buttons).
#[derive(Clone, Copy)]
pub struct DesktopKeymap {
    registry: Signal<KeymapRegistry>,
    recording: Signal<bool>,
    recording_action: Signal<Option<String>>,
}

impl DesktopKeymap {
    pub fn new(initial: KeymapRegistry) -> Self {
        Self {
            registry: signal(initial),
            recording: signal(false),
            recording_action: signal(None),
        }
    }

    pub fn with_desktop_defaults() -> Self {
        Self::new(KeymapRegistry::with_desktop_defaults())
    }

    pub fn read<R>(&self, f: impl FnOnce(&KeymapRegistry) -> R) -> R {
        self.registry.with(f)
    }

    pub fn update<R>(&self, f: impl FnOnce(&mut KeymapRegistry) -> R) -> R {
        let mut out = None;
        self.registry.update(|reg| {
            out = Some(f(reg));
        });
        out.expect("registry update closure must execute")
    }

    pub fn display_label(&self, action_id: &str) -> Option<String> {
        let os = current_os();
        self.registry.with(|reg| reg.display_label(action_id, os))
    }

    pub fn rebind(&self, action_id: &str, new_shortcut: &str) -> Result<(), KeymapRebindError> {
        let os = current_os();
        self.update(|reg| reg.rebind(action_id, new_shortcut, os))
    }

    pub fn rebind_replacing_conflicts(
        &self,
        action_id: &str,
        new_shortcut: &str,
    ) -> Result<Vec<String>, KeymapRebindError> {
        let os = current_os();
        self.update(|reg| reg.rebind_replacing_conflicts(action_id, new_shortcut, os))
    }

    pub fn unbind(&self, action_id: &str) -> Result<(), KeymapRebindError> {
        self.update(|reg| reg.unbind(action_id))
    }

    pub fn reset_action(&self, action_id: &str) -> Result<(), KeymapRebindError> {
        self.update(|reg| reg.reset_action(action_id))
    }

    pub fn reset_all(&self) {
        self.update(|reg| reg.reset_all());
    }

    pub fn to_persisted(&self) -> PersistedKeymap {
        self.registry.with(KeymapRegistry::to_persisted)
    }

    pub fn apply_persisted(&self, persisted: &PersistedKeymap) {
        let os = current_os();
        self.update(|reg| reg.apply_persisted(persisted, os));
    }

    /// Suspends all bound desktop commands while a user is recording/editing a shortcut (`§00.5`).
    pub fn set_recording(&self, recording: bool) {
        self.recording.set(recording);
        if !recording {
            self.recording_action.set(None);
        }
    }

    pub fn is_recording(&self) -> bool {
        self.recording.get() || self.recording_action.with(|a| a.is_some())
    }

    /// Starts recording a shortcut exclusively for `action_id`, cancelling any previously
    /// active recorder button bound to this keymap.
    pub fn start_recording_action(&self, action_id: impl Into<String>) {
        self.recording_action.set(Some(action_id.into()));
        self.recording.set(true);
    }

    /// Stops recording only if `action_id` is the currently active recorder.
    pub fn stop_recording_action(&self, action_id: &str) {
        let matched = self
            .recording_action
            .with_untracked(|cur| cur.as_deref() == Some(action_id));
        if matched {
            self.recording_action.set(None);
            self.recording.set(false);
        }
    }

    /// Reactively returns whether `action_id` is the currently active recorder.
    pub fn is_recording_action(&self, action_id: &str) -> bool {
        self.recording_action
            .with(|cur| cur.as_deref() == Some(action_id))
    }

    /// Untracked check for whether `action_id` is the currently active recorder.
    pub fn is_recording_action_untracked(&self, action_id: &str) -> bool {
        self.recording_action
            .with_untracked(|cur| cur.as_deref() == Some(action_id))
    }
}

/// Reactively registers active [`DesktopKeymap`] bindings with NSH 0.9.0's `on_key_with`.
///
/// Honors:
/// - **Recording isolation**: binds nothing while `keymap.is_recording()` is true.
/// - **Modal isolation**: when `modal_open()` is true, only `KeymapScope::Modal` actions are active.
/// - **Page precedence**: `KeymapScope::Page(p)` overrides matching `KeymapScope::Global` strokes.
/// - **IME & Input protection**: `ime_safe` actions bind with `When::Auto`, so typing and IME
///   composition inside focused inputs are never hijacked.
/// - **Reserved-key safety**: skips any invalid/reserved stroke without panicking.
pub fn bind_desktop_keymap(
    keymap: DesktopKeymap,
    active_pages: impl Fn() -> Vec<String> + Copy + 'static,
    modal_open: impl Fn() -> bool + Copy + 'static,
    on_dispatch: impl Fn(&str) + Clone + 'static,
) {
    effect(move || {
        if keymap.is_recording() {
            return;
        }
        let os = current_os();
        let is_modal = modal_open();
        let pages = active_pages();

        let bindings: Vec<(String, String, bool)> = keymap.read(|reg| {
            let mut candidates: Vec<(u8, String, String, Keystroke, bool)> = Vec::new();
            for action in reg.actions() {
                let priority = match &action.scope {
                    KeymapScope::Modal if is_modal => 3,
                    KeymapScope::Page(p) if !is_modal && pages.iter().any(|ap| ap == p) => 2,
                    KeymapScope::Global if !is_modal => 1,
                    _ => continue,
                };
                let Some(raw) = reg.effective_shortcut(&action.id) else {
                    continue;
                };
                if let Ok((norm, stroke)) = validate_desktop_shortcut(raw, os) {
                    candidates.push((priority, action.id.clone(), norm, stroke, action.ime_safe));
                }
            }
            // Higher-priority scopes win for any duplicate keystroke.
            candidates.sort_by_key(|a| std::cmp::Reverse(a.0));
            let mut seen_strokes = HashSet::new();
            let mut active = Vec::new();
            for (_, id, norm, stroke, ime_safe) in candidates {
                if seen_strokes.insert(stroke) {
                    active.push((id, norm, ime_safe));
                }
            }
            active
        });

        for (action_id, shortcut, ime_safe) in bindings {
            let dispatch = on_dispatch.clone();
            let opts = KeyOptions {
                scope: KeyScope::Window,
                when: if ime_safe { When::Auto } else { When::Always },
                repeat: false,
                pass_through: false,
                for_focus: false,
                over_focused: OverFocused::Never,
            };
            on_key_with(&shortcut, opts, move |_| dispatch(&action_id));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_actions_avoid_reserved_keys_and_validate_cleanly_across_os() {
        let reg = KeymapRegistry::with_desktop_defaults();
        for os in [Os::Windows, Os::MacOs, Os::Linux] {
            for action in reg.actions() {
                let raw = reg
                    .effective_shortcut(&action.id)
                    .expect("default desktop action must have shortcut");
                assert!(
                    validate_desktop_shortcut(raw, os).is_ok(),
                    "action `{}` default `{raw}` must be non-reserved on {os:?}",
                    action.id
                );
            }
            assert_eq!(
                reg.effective_shortcut(actions::WINDOW_FULLSCREEN),
                Some("alt+enter")
            );
        }
        // F11 must fail safely with Reserved instead of panicking on Windows/Linux.
        assert!(matches!(
            validate_desktop_shortcut("f11", Os::Windows),
            Err(ShortcutValidationError::Reserved { .. })
        ));
    }

    #[test]
    fn rebind_conflict_detection_replace_unbind_reset_and_persistence_roundtrip() {
        let mut reg = KeymapRegistry::with_desktop_defaults();
        let os = Os::Windows;

        // Reserved key rejected cleanly.
        assert!(matches!(
            reg.rebind(actions::WINDOW_FULLSCREEN, "F11", os),
            Err(KeymapRebindError::Validation(
                ShortcutValidationError::Reserved { .. }
            ))
        ));

        // Duplicate conflict across Global (`app.settings`) and Page("main") (`search.focus`).
        let conflict = reg.rebind(actions::SEARCH_FOCUS, "ctrl+,", os);
        assert!(matches!(
            conflict,
            Err(KeymapRebindError::Conflict {
                ref existing_action_id,
                ..
            }) if existing_action_id == actions::APP_SETTINGS
        ));

        // Unrelated page scopes do NOT conflict with each other.
        reg.register_action(KeymapAction::new(
            "reader.toggle_hud",
            KeymapScope::Page("reader".to_owned()),
            "切换 HUD",
            "Toggle HUD",
            Some("mod+h"),
        ));
        reg.register_action(KeymapAction::new(
            "settings.export",
            KeymapScope::Page("settings".to_owned()),
            "导出设置",
            "Export Settings",
            None,
        ));
        assert!(reg.rebind("settings.export", "ctrl+h", os).is_ok());

        // Replace conflict explicitly unbinds conflicting Global action.
        let displaced = reg
            .rebind_replacing_conflicts(actions::SEARCH_FOCUS, "ctrl+,", os)
            .unwrap();
        assert_eq!(displaced, vec![actions::APP_SETTINGS.to_owned()]);
        assert_eq!(reg.effective_shortcut(actions::APP_SETTINGS), None);
        assert_eq!(
            reg.effective_shortcut(actions::SEARCH_FOCUS),
            Some("ctrl+,")
        );

        // Persist JSON and reload cleanly into a fresh registry.
        let json = reg.to_persisted().to_json_string().unwrap();
        let mut restored = KeymapRegistry::with_desktop_defaults();
        restored.register_action(KeymapAction::new(
            "reader.toggle_hud",
            KeymapScope::Page("reader".to_owned()),
            "切换 HUD",
            "Toggle HUD",
            Some("mod+h"),
        ));
        restored.register_action(KeymapAction::new(
            "settings.export",
            KeymapScope::Page("settings".to_owned()),
            "导出设置",
            "Export Settings",
            None,
        ));
        let parsed = PersistedKeymap::from_json_str(&json).unwrap();
        restored.apply_persisted(&parsed, os);
        assert_eq!(restored.effective_shortcut(actions::APP_SETTINGS), None);
        assert_eq!(
            restored.effective_shortcut(actions::SEARCH_FOCUS),
            Some("ctrl+,")
        );

        // Reset single action vs reset all.
        restored.reset_action(actions::APP_SETTINGS).unwrap();
        assert_eq!(
            restored.effective_shortcut(actions::APP_SETTINGS),
            Some("mod+,")
        );
        restored.reset_all();
        assert_eq!(
            restored.effective_shortcut(actions::SEARCH_FOCUS),
            Some("mod+f")
        );
    }

    #[test]
    fn shortcut_from_key_event_normalizes_chords_and_ignores_bare_modifiers() {
        let mut ev = KeyEvent::default();
        ev.key = "Control".into();
        ev.modifiers.ctrl = true;
        assert_eq!(shortcut_from_key_event(&ev, Os::Windows), None);

        ev.key = "F".into();
        ev.code = "KeyF".into();
        ev.modifiers.ctrl = true;
        ev.modifiers.shift = true;
        assert_eq!(
            shortcut_from_key_event(&ev, Os::Windows).as_deref(),
            Some("mod+shift+f")
        );

        let mut mac_ev = KeyEvent::default();
        mac_ev.key = ",".into();
        mac_ev.code = "Comma".into();
        mac_ev.modifiers.cmd = true;
        assert_eq!(
            shortcut_from_key_event(&mac_ev, Os::MacOs).as_deref(),
            Some("mod+,")
        );

        let mut fn_ev = KeyEvent::default();
        fn_ev.key = "F11".into();
        assert_eq!(
            shortcut_from_key_event(&fn_ev, Os::Windows).as_deref(),
            Some("f11")
        );
    }
}

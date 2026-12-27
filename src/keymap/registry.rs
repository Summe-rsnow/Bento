//! Pure in-memory keymap registry, conflict detection, and JSON persistence.

use std::collections::{BTreeMap, HashSet};
use std::fmt;

use nsh_core::platform::Os;
use serde::{Deserialize, Serialize};

use super::shortcut::{ShortcutValidationError, format_shortcut_label, validate_desktop_shortcut};
use super::{KeymapAction, standard_desktop_actions};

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

    /// Returns all actions in overlapping scopes that currently bind the same `Keystroke`.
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

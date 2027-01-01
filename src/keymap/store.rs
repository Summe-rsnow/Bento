//! Storage-backed desktop keymap store unifying load, persist, label lookup,
//! rebinding, conflict replacement, unbinding, reset, and recording isolation.

use nsh_core::prelude::*;
use nsh_core::storage::Storage;

use super::bind::DesktopKeymap;
use super::registry::{KeymapRebindError, KeymapRegistry, PersistedKeymap};

/// Reactive, `Storage`-backed desktop keymap store reusable across Bento desktop apps.
///
/// Apps supply their storage key (e.g. `"ramen.keymap.v1"`) and command registry once;
/// all load/persist/rebind/reset/recording boilerplate stays in `Bento`.
#[derive(Clone, Copy)]
pub struct KeymapStore {
    storage_key: &'static str,
    keymap: DesktopKeymap,
    persist_enabled: Signal<bool>,
}

impl KeymapStore {
    /// Creates a new store bound to `storage_key` with persistence enabled by default.
    pub fn new(storage_key: &'static str, registry: KeymapRegistry) -> Self {
        Self {
            storage_key,
            keymap: DesktopKeymap::new(registry),
            persist_enabled: signal(true),
        }
    }

    /// Storage key used when reading/writing persisted overrides in [`Storage`].
    pub const fn storage_key(&self) -> &'static str {
        self.storage_key
    }

    /// Underlying reactive [`DesktopKeymap`] controller (for `bind_desktop_keymap` and UI cards).
    pub const fn keymap(&self) -> DesktopKeymap {
        self.keymap
    }

    /// Enables or disables automatic writes to [`Storage`] (e.g. during headless/test mode).
    pub fn set_persist_enabled(&self, enabled: bool) {
        self.persist_enabled.set(enabled);
    }

    /// Loads persisted overrides from [`Storage`], falling back to `fallback` when absent.
    /// Resets to defaults first so reloading an empty profile clears stale overrides.
    pub fn load_with_fallback(&self, fallback: impl FnOnce() -> Option<String>) {
        self.keymap.reset_all();
        let Some(raw) = Storage::get_item(self.storage_key).or_else(fallback) else {
            return;
        };
        match PersistedKeymap::from_json_str(&raw) {
            Ok(persisted) => self.keymap.apply_persisted(&persisted),
            Err(err) => log::warn!(
                "Failed to parse persisted keymap `{}`: {err}",
                self.storage_key
            ),
        }
    }

    /// Loads persisted overrides from [`Storage`] (no secondary fallback).
    pub fn load(&self) {
        self.load_with_fallback(|| None);
    }

    /// Serializes and persists current overrides to [`Storage`] when persistence is enabled.
    /// Returns the written JSON string so apps with secondary backends (e.g. `redb`) can mirror it.
    pub fn persist(&self) -> Option<String> {
        if !self.persist_enabled.get_untracked() {
            return None;
        }
        match self.keymap.to_persisted().to_json_string() {
            Ok(json) => {
                if let Err(err) = Storage::set_item(self.storage_key, json.clone()) {
                    log::warn!("Failed to persist keymap `{}`: {err}", self.storage_key);
                }
                Some(json)
            }
            Err(err) => {
                log::warn!("Failed to serialize keymap `{}`: {err}", self.storage_key);
                None
            }
        }
    }

    /// Returns the active platform-formatted shortcut label for `action_id` (reactively tracked).
    pub fn display_label(&self, action_id: &str) -> Option<String> {
        self.keymap.display_label(action_id)
    }

    /// Validates and rebinds `action_id`, persisting overrides on success.
    pub fn rebind(
        &self,
        action_id: &str,
        new_shortcut: &str,
    ) -> Result<Option<String>, KeymapRebindError> {
        self.keymap.rebind(action_id, new_shortcut)?;
        Ok(self.persist())
    }

    /// Unbinds conflicting actions in overlapping scopes, binds `action_id`, and persists.
    pub fn rebind_replacing_conflicts(
        &self,
        action_id: &str,
        new_shortcut: &str,
    ) -> Result<(Vec<String>, Option<String>), KeymapRebindError> {
        let displaced = self
            .keymap
            .rebind_replacing_conflicts(action_id, new_shortcut)?;
        Ok((displaced, self.persist()))
    }

    /// Explicitly unbinds `action_id` and persists.
    pub fn unbind(&self, action_id: &str) -> Result<Option<String>, KeymapRebindError> {
        self.keymap.unbind(action_id)?;
        Ok(self.persist())
    }

    /// Restores `action_id` to its default shortcut and persists.
    pub fn reset_action(&self, action_id: &str) -> Result<Option<String>, KeymapRebindError> {
        self.keymap.reset_action(action_id)?;
        Ok(self.persist())
    }

    /// Restores all shortcuts to defaults and persists.
    pub fn reset_all(&self) -> Option<String> {
        self.keymap.reset_all();
        self.persist()
    }

    /// Suspends bound desktop commands while a shortcut recorder is active.
    pub fn set_recording(&self, recording: bool) {
        self.keymap.set_recording(recording);
    }

    /// Reactively returns `true` when shortcut recording is active.
    pub fn is_recording(&self) -> bool {
        self.keymap.is_recording()
    }
}

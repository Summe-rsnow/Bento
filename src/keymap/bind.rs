//! Reactive desktop keymap controller and NSH `on_key_with` binder.

use std::collections::HashSet;

use nsh_core::keymap::{Keystroke, OverFocused, When};
use nsh_core::prelude::*;

use crate::hotkey::current_os;

use super::KeymapScope;
use super::registry::{KeymapRebindError, KeymapRegistry, PersistedKeymap};
use super::shortcut::validate_desktop_shortcut;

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

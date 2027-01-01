//! Surface-global reactive auto-start controller and one-shot convenience helpers.

use std::io;

use nsh_core::prelude::{global, spawn};

use crate::i18n::{self, CopyKey, bento_locale_untracked};
use crate::shell::NoticeCenter;

use super::{AUTOSTART_SILENT_ARG, AutoStartConfig};

#[derive(Debug, Clone, PartialEq, Eq)]
struct AutoStartState {
    app_id: Option<&'static str>,
    legacy_name: Option<&'static str>,
    args: &'static [&'static str],
    enabled: bool,
    test_mode: bool,
}

impl Default for AutoStartState {
    fn default() -> Self {
        Self {
            app_id: None,
            legacy_name: None,
            args: &[AUTOSTART_SILENT_ARG],
            enabled: false,
            test_mode: false,
        }
    }
}

fn config_for(app_id: &str, legacy_name: Option<&str>, args: &[&str]) -> AutoStartConfig {
    let mut cfg = AutoStartConfig::new(app_id).with_args(args.iter().copied());
    if let Some(legacy) = legacy_name {
        cfg = cfg.with_legacy_name(legacy);
    }
    cfg
}

/// Initializes the surface-global reactive auto-start controller for `app_id`
/// (with an optional `legacy_name` to migrate from), registering [`AUTOSTART_SILENT_ARG`]
/// (`"--silent"`) so launch-at-login starts silently in the system tray.
///
/// If launch-at-login is already enabled (under `app_id` or `legacy_name`), automatically
/// migrates/rewrites the entry on startup to ensure the canonical key and `--silent` flag
/// are present (skipped during `nsh run` dev sessions when `NSH_APP_DIR` is set).
///
/// On OS query error, logs a warning via `log::warn!` and defaults to `false`.
pub fn init_autostart(app_id: &'static str, legacy_name: Option<&'static str>) {
    init_autostart_with_args(app_id, legacy_name, &[AUTOSTART_SILENT_ARG]);
}

/// Variant of [`init_autostart`] specifying explicit launch arguments to register
/// (defaults to `&[AUTOSTART_SILENT_ARG]` in [`init_autostart`]).
pub fn init_autostart_with_args(
    app_id: &'static str,
    legacy_name: Option<&'static str>,
    args: &'static [&'static str],
) {
    let cfg = config_for(app_id, legacy_name, args);
    let enabled = match cfg.is_enabled() {
        Ok(v) => v,
        Err(err) => {
            log::warn!("failed to query autostart state for {app_id}: {err}");
            false
        }
    };
    if enabled
        && std::env::var_os("NSH_APP_DIR").is_none()
        && let Err(err) = cfg.sync_if_enabled()
    {
        log::warn!("failed to migrate autostart entry for {app_id}: {err}");
    }
    let next_state = AutoStartState {
        app_id: Some(app_id),
        legacy_name,
        args,
        enabled,
        test_mode: false,
    };
    // Defer the reactive write out of any caller's component body (NSH 0.12.0 debug warning).
    spawn(async move {
        global::<AutoStartState>().set(next_state);
    });
}

/// Initializes the surface-global auto-start controller in in-memory test mode so
/// headless UI tests never read or mutate the live OS registry / autostart directory.
pub fn init_autostart_for_test(initial: bool) {
    global::<AutoStartState>().set(AutoStartState {
        app_id: None,
        legacy_name: None,
        args: &[AUTOSTART_SILENT_ARG],
        enabled: initial,
        test_mode: true,
    });
}

/// Reactively reads whether launch-at-login is currently enabled in the global controller.
pub fn autostart_enabled() -> bool {
    global::<AutoStartState>().with(|s| s.enabled)
}

/// Re-synchronizes the global auto-start state from the OS (no-op in test mode).
pub fn refresh_autostart() {
    let state = global::<AutoStartState>();
    let (test_mode, app_id, legacy_name, args) =
        state.with_untracked(|s| (s.test_mode, s.app_id, s.legacy_name, s.args));
    if test_mode {
        return;
    }
    let Some(app_id) = app_id else {
        return;
    };
    match config_for(app_id, legacy_name, args).is_enabled() {
        Ok(actual) => {
            state.update(|s| {
                if s.enabled != actual {
                    s.enabled = actual;
                }
            });
        }
        Err(err) => {
            log::warn!("failed to refresh autostart state for {app_id}: {err}");
        }
    }
}

/// Updates the global auto-start setting and emits a [`NoticeCenter::global`] toast.
///
/// Re-exported as [`crate::shell::set_autostart_enabled`].
/// In test mode, updates the reactive signal in memory without touching the OS.
pub fn set_global_autostart_enabled(enabled: bool) {
    let state = global::<AutoStartState>();
    let (test_mode, app_id, legacy_name, args) =
        state.with_untracked(|s| (s.test_mode, s.app_id, s.legacy_name, s.args));
    let locale = bento_locale_untracked();

    if test_mode {
        state.update(|s| s.enabled = enabled);
        NoticeCenter::global().notify_ok(i18n::tr(
            locale,
            if enabled {
                CopyKey::AutoStartEnabled
            } else {
                CopyKey::AutoStartDisabled
            },
        ));
        return;
    }

    let Some(app_id) = app_id else {
        log::warn!("autostart controller was not initialized before toggling");
        NoticeCenter::global().notify_bad(i18n::tr(locale, CopyKey::AutoStartUninitialized));
        return;
    };

    let cfg = config_for(app_id, legacy_name, args);
    match cfg.set_enabled(enabled) {
        Ok(()) => {
            state.update(|s| s.enabled = enabled);
            NoticeCenter::global().notify_ok(i18n::tr(
                locale,
                if enabled {
                    CopyKey::AutoStartEnabled
                } else {
                    CopyKey::AutoStartDisabled
                },
            ));
        }
        Err(err) => {
            log::warn!("failed to set autostart for {app_id} to {enabled}: {err}");
            let actual = cfg.is_enabled().unwrap_or(false);
            state.update(|s| s.enabled = actual);
            NoticeCenter::global().notify_bad(i18n::autostart_error(locale, &err));
        }
    }
}

/// Returns whether launch-at-login is currently enabled for `app_name`.
pub fn is_autostart_enabled(app_name: &str) -> io::Result<bool> {
    AutoStartConfig::new(app_name).is_enabled()
}

/// Registers the current executable to launch at user login under `app_name`.
pub fn enable_autostart(app_name: &str) -> io::Result<()> {
    AutoStartConfig::new(app_name).enable()
}

/// Removes the launch-at-login registration for `app_name`. Succeeds if already disabled.
pub fn disable_autostart(app_name: &str) -> io::Result<()> {
    AutoStartConfig::new(app_name).disable()
}

/// Enables or disables launch-at-login for `app_name` using the current executable.
pub fn set_autostart_enabled(app_name: &str, enabled: bool) -> io::Result<()> {
    AutoStartConfig::new(app_name).set_enabled(enabled)
}

//! Hidden-title-bar window lifecycle, placement persistence, fullscreen, and taskbar progress.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use nsh_core::desktop::{
    ProgressState, TitleBarOptions, TitleBarStyle, WindowAttributes, WindowKind, WindowMode,
    WindowPlacement, WindowProgress,
};
use nsh_core::element::desktop::{Window, WindowRef, current_window, on_reopen, window};
use nsh_core::prelude::*;
use nsh_core::storage::Storage;

use crate::settings_store::AppSettingsStore;

/// Default `Storage` key used by [`remember_window_placement`].
pub const DEFAULT_WINDOW_PLACEMENT_KEY: &str = "bento.window.placement.v1";

type PlacementSaverEntry = (String, u64, Rc<dyn Fn()>);

#[derive(Clone, Default)]
struct WindowPlacementRegistry {
    next_id: u64,
    entries: Vec<PlacementSaverEntry>,
}

/// Checks whether `placement` has finite coordinates, positive size, and meets `min_width`/`min_height`.
pub fn is_valid_window_placement(
    placement: &WindowPlacement,
    min_width: f32,
    min_height: f32,
) -> bool {
    let b = placement.bounds;
    b.origin.x.0.is_finite()
        && b.origin.y.0.is_finite()
        && b.size.width.0.is_finite()
        && b.size.height.0.is_finite()
        && b.size.width.0 > 0.0
        && b.size.height.0 > 0.0
        && b.size.width.0 >= min_width
        && b.size.height.0 >= min_height
}

/// Immediately persists `window`'s current placement under `storage_key` when it is visible,
/// not minimized, and satisfies [`is_valid_window_placement`].
pub fn save_window_placement(
    window: &WindowRef,
    storage_key: &str,
    min_width: f32,
    min_height: f32,
) {
    let Some(st) = window.state() else {
        return;
    };
    if st.minimized
        || !st.visible
        || !is_valid_window_placement(&st.placement, min_width, min_height)
    {
        return;
    }
    if let Ok(json) = serde_json::to_string(&st.placement) {
        let _ = Storage::set_item(storage_key, json);
    }
}

/// Restores and remembers `window`'s size and position under [`DEFAULT_WINDOW_PLACEMENT_KEY`].
pub fn remember_window_placement(window: WindowRef, min_width: f32, min_height: f32) {
    remember_window_placement_with_key(window, DEFAULT_WINDOW_PLACEMENT_KEY, min_width, min_height);
}

/// Restores `window`'s placement from `storage_key` (if valid), debounces changes by 250ms,
/// and flushes the latest valid placement before hiding to tray or quitting.
pub fn remember_window_placement_with_key(
    window: WindowRef,
    storage_key: &str,
    min_width: f32,
    min_height: f32,
) {
    let key: Rc<str> = Rc::from(storage_key);
    let restored = Storage::get_item(&key)
        .and_then(|raw| serde_json::from_str::<WindowPlacement>(&raw).ok())
        .filter(|p| is_valid_window_placement(p, min_width, min_height));

    if let Some(saved) = restored {
        window.set_placement(saved);
    }

    let latest_valid: Rc<RefCell<Option<WindowPlacement>>> = Rc::new(RefCell::new(restored));
    let last_saved: Rc<RefCell<Option<WindowPlacement>>> = Rc::new(RefCell::new(restored));

    let persist_if_changed = {
        let key = Rc::clone(&key);
        let last_saved = Rc::clone(&last_saved);
        move |placement: WindowPlacement| {
            if *last_saved.borrow() == Some(placement) {
                return;
            }
            if let Ok(json) = serde_json::to_string(&placement)
                && Storage::set_item(&*key, json).is_ok()
            {
                *last_saved.borrow_mut() = Some(placement);
            }
        }
    };

    let flush_now = {
        let window = window.clone();
        let latest_valid = Rc::clone(&latest_valid);
        let persist_if_changed = persist_if_changed.clone();
        Rc::new(move || {
            let live = untracked(|| window.state()).and_then(|st| {
                (!st.minimized
                    && st.visible
                    && is_valid_window_placement(&st.placement, min_width, min_height))
                .then_some(st.placement)
            });
            if let Some(placement) = live {
                *latest_valid.borrow_mut() = Some(placement);
                persist_if_changed(placement);
            } else if let Some(cached) = *latest_valid.borrow() {
                persist_if_changed(cached);
            }
        })
    };

    let reg = global::<WindowPlacementRegistry>();
    let win_id = window.id().to_owned();
    let mut reg_id = 0_u64;
    {
        let flush_for_reg = Rc::clone(&flush_now);
        let win_id_insert = win_id.clone();
        reg.update(|r| {
            r.next_id = r.next_id.wrapping_add(1);
            reg_id = r.next_id;
            r.entries.retain(|(id, _, _)| id != &win_id_insert);
            r.entries.push((win_id_insert, reg_id, flush_for_reg));
        });
    }
    cleanup(move || {
        if let Some(reg) = try_global::<WindowPlacementRegistry>() {
            reg.update(|r| r.entries.retain(|(_, id, _)| *id != reg_id));
        }
    });

    {
        let window = window.clone();
        let latest_valid = Rc::clone(&latest_valid);
        let last_saved = Rc::clone(&last_saved);
        effect(move || {
            let Some(st) = window.state() else {
                return;
            };
            if st.minimized
                || !st.visible
                || !is_valid_window_placement(&st.placement, min_width, min_height)
            {
                return;
            }
            let placement = st.placement;
            *latest_valid.borrow_mut() = Some(placement);
            if *last_saved.borrow() == Some(placement) {
                return;
            }
            let persist = persist_if_changed.clone();
            let task = set_timeout(Duration::from_millis(250), move || {
                persist(placement);
            });
            cleanup(move || task.cancel());
        });
    }

    super::on_app_quit(move || {
        flush_now();
        std::future::ready(())
    });
}

pub(crate) fn flush_registered_window_placement(window: &WindowRef) {
    let Some(reg) = try_global::<WindowPlacementRegistry>() else {
        return;
    };
    let flusher = reg.with_untracked(|r| {
        r.entries
            .iter()
            .rev()
            .find(|(id, _, _)| id == window.id())
            .map(|(_, _, f)| Rc::clone(f))
    });
    if let Some(flush) = flusher {
        flush();
    }
}

/// Configuration for [`desktop_window_with_options`] and [`init_desktop_window_with_options`].
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DesktopWindowOptions {
    pub min_width: f32,
    pub min_height: f32,
    pub title_bar_height: f32,
    /// Whether the window starts hidden in the system tray (no initial show / flash):
    /// - `None` (default): follows [`is_silent_launch()`] (or [`set_silent_launch_for_test`]).
    /// - `Some(true)`: always starts hidden (`WindowRequest::Hide` emitted on mount).
    /// - `Some(false)`: always starts visible even if silent CLI args are present.
    pub start_hidden: Option<bool>,
}

impl DesktopWindowOptions {
    /// Creates standard desktop window options with `start_hidden: None` (auto-detect via [`is_silent_launch`]).
    pub const fn new(min_width: f32, min_height: f32, title_bar_height: f32) -> Self {
        Self {
            min_width,
            min_height,
            title_bar_height,
            start_hidden: None,
        }
    }

    /// Overrides whether the window starts hidden in the system tray.
    pub const fn start_hidden(mut self, hidden: bool) -> Self {
        self.start_hidden = Some(hidden);
        self
    }
}

impl Default for DesktopWindowOptions {
    fn default() -> Self {
        Self::new(820.0, 540.0, 48.0)
    }
}

#[derive(Default, Clone, Copy)]
struct SilentLaunchTestOverride(Option<bool>);

/// Forces [`desktop_window`] / [`init_desktop_window`] silent-startup behavior inside the active
/// test `Core` surface without mutating process command-line arguments.
pub fn set_silent_launch_for_test(silent: bool) {
    if let Some(sig) = try_global::<SilentLaunchTestOverride>() {
        sig.set(SilentLaunchTestOverride(Some(silent)));
    }
}

/// Clears any per-surface test override set by [`set_silent_launch_for_test`].
pub fn clear_silent_launch_for_test() {
    if let Some(sig) = try_global::<SilentLaunchTestOverride>() {
        sig.set(SilentLaunchTestOverride(None));
    }
}

fn resolve_start_hidden(explicit: Option<bool>) -> bool {
    if let Some(v) = explicit {
        return v;
    }
    if let Some(sig) = try_global::<SilentLaunchTestOverride>()
        && let Some(forced) = sig.with_untracked(|s| s.0)
    {
        return forced;
    }
    #[cfg(feature = "autostart")]
    {
        crate::autostart::is_silent_launch()
    }
    #[cfg(not(feature = "autostart"))]
    {
        false
    }
}

fn desktop_window_attributes(
    min_width: f32,
    min_height: f32,
    title_bar_height: f32,
) -> WindowAttributes {
    let mut tb = TitleBarOptions::default();
    tb.style = TitleBarStyle::Hidden;
    tb.height = Some(px(title_bar_height));
    let mut attrs = WindowAttributes::default();
    attrs.title_bar = Some(tb);
    attrs.min_size = Some(Some(size(px(min_width), px(min_height))));
    attrs.close_on_press = Some(false);
    attrs
}

/// Configures `current_window()` with a hidden native title bar, minimum size bounds,
/// and intercepted close button (`close_on_press = false`), hiding immediately when
/// launched with [`is_silent_launch()`].
///
/// Under NSH 0.7+ Window Model v2, call this inside a [`window()`] / [`desktop_window()`]
/// content builder so [`current_window()`] targets the visible window rather than the
/// invisible app host.
pub fn init_desktop_window(min_width: f32, min_height: f32, title_bar_height: f32) {
    init_desktop_window_with_options(DesktopWindowOptions::new(
        min_width,
        min_height,
        title_bar_height,
    ));
}

/// Variant of [`init_desktop_window`] accepting [`DesktopWindowOptions`].
pub fn init_desktop_window_with_options(options: DesktopWindowOptions) {
    let win = current_window();
    win.set(desktop_window_attributes(
        options.min_width,
        options.min_height,
        options.title_bar_height,
    ));
    if resolve_start_hidden(options.start_hidden) {
        win.hide();
    }
}

/// Restores, shows, and focuses `window` (used when restoring from tray, global hotkeys,
/// or `singleInstance` reopen events).
pub fn restore_and_focus_window(window: &WindowRef) {
    window.restore();
    window.show();
    window.focus();
}

/// Returns `true` when `window` is currently in [`WindowMode::FullScreen`].
pub fn is_window_fullscreen(window: &WindowRef) -> bool {
    window
        .state()
        .is_some_and(|st| st.mode == WindowMode::FullScreen)
}

/// Sets `window` to [`WindowMode::FullScreen`] when `fullscreen` is true, or
/// [`WindowMode::Normal`] otherwise.
pub fn set_window_fullscreen(window: &WindowRef, fullscreen: bool) {
    window.set_mode(if fullscreen {
        WindowMode::FullScreen
    } else {
        WindowMode::Normal
    });
}

/// Toggles `window` between [`WindowMode::FullScreen`] and [`WindowMode::Normal`].
pub fn toggle_window_fullscreen(window: &WindowRef) {
    let fullscreen = untracked(|| is_window_fullscreen(window));
    set_window_fullscreen(window, !fullscreen);
}

#[derive(Default, Clone)]
struct ReopenBoundWindows {
    next_id: u64,
    entries: Vec<(String, u64)>,
}

/// Registers an `on_reopen` listener under the current owner that restores, shows,
/// and focuses `window` when a `singleInstance` relaunch or OS reopen occurs.
///
/// Deduplicated per window id so calling both [`desktop_window`] and [`super::bind_close_handler`]
/// registers only a single active listener.
pub fn bind_reopen_handler(window: WindowRef) {
    let Some(reg) = try_global::<ReopenBoundWindows>() else {
        return;
    };
    let win_id = window.id().to_owned();
    let already_bound = reg.with_untracked(|r| r.entries.iter().any(|(id, _)| id == &win_id));
    if already_bound {
        return;
    }
    let mut reg_id = 0_u64;
    reg.update(|r| {
        r.next_id = r.next_id.wrapping_add(1);
        reg_id = r.next_id;
        r.entries.push((win_id, reg_id));
    });
    cleanup(move || {
        if let Some(reg) = try_global::<ReopenBoundWindows>() {
            reg.update(|r| r.entries.retain(|(_, id)| *id != reg_id));
        }
    });
    on_reopen(move || {
        restore_and_focus_window(&window);
    });
}

/// Builds the primary desktop window (`id = "main"`, `WindowKind::Normal`) configured for
/// NSH 0.7+ Window Model v2 with a hidden native title bar, minimum size bounds,
/// intercepted close presses (`close_on_press = false`), automatic `on_reopen`
/// restore/focus handling, and automatic silent startup in tray when [`is_silent_launch()`]
/// is true.
///
/// Inside `content()`, [`current_window()`] resolves to this window's [`WindowRef`] (so
/// [`remember_window_placement`], [`super::bind_close_handler`], and [`set_window_progress`]
/// target the visible window rather than the invisible app host).
pub fn desktop_window<E: IntoElements>(
    title: impl IntoReactive<String>,
    min_width: f32,
    min_height: f32,
    title_bar_height: f32,
    content: impl Fn() -> E + 'static,
) -> Window {
    desktop_window_with_options(
        title,
        DesktopWindowOptions::new(min_width, min_height, title_bar_height),
        content,
    )
}

/// Variant of [`desktop_window`] accepting [`DesktopWindowOptions`] (for explicit
/// `start_hidden` control in apps or headless tests).
pub fn desktop_window_with_options<E: IntoElements>(
    title: impl IntoReactive<String>,
    options: DesktopWindowOptions,
    content: impl Fn() -> E + 'static,
) -> Window {
    let attrs = desktop_window_attributes(
        options.min_width,
        options.min_height,
        options.title_bar_height,
    );
    window()
        .id("main")
        .kind(WindowKind::Normal)
        .title(title)
        .attributes(attrs)
        .content(move || {
            let win = current_window();
            if resolve_start_hidden(options.start_hidden) {
                win.hide();
            }
            bind_reopen_handler(win);
            content()
        })
}

/// Updates taskbar (Windows/Linux) or Dock (macOS) progress on `window`.
///
/// Finite values in `value` are clamped to `0.0..=1.0`; non-finite values are treated as `None`.
pub fn set_window_progress(window: &WindowRef, state: ProgressState, value: Option<f32>) {
    let mut progress = WindowProgress::default();
    progress.state = state;
    progress.value = value
        .filter(|v| v.is_finite())
        .map(|v| Percentage(v.clamp(0.0, 1.0)));
    let mut attrs = WindowAttributes::default();
    attrs.progress = Some(Some(progress));
    window.set(attrs);
}

/// Clears any taskbar / Dock progress indicator on `window`.
pub fn clear_window_progress(window: &WindowRef) {
    let mut attrs = WindowAttributes::default();
    attrs.progress = Some(None);
    window.set(attrs);
}

/// Configuration for [`desktop_app_bootstrap`].
#[derive(Clone, Copy)]
pub struct DesktopBootstrapConfig {
    pub title: &'static str,
    pub window: DesktopWindowOptions,
    pub window_storage_key: &'static str,
    pub base_theme_json: &'static str,
    pub settings: AppSettingsStore,
}

/// Standard desktop application bootstrap wrapping [`desktop_window_with_options`]:
/// applies [`AppSettingsStore`] (theme mode, locale, motion preference, font scale),
/// binds reactive accent theming, and installs debounced [`remember_window_placement_with_key`].
pub fn desktop_app_bootstrap<E: IntoElements>(
    config: DesktopBootstrapConfig,
    setup: impl Fn(WindowRef, AppSettingsStore) -> E + 'static,
) -> Window {
    desktop_window_with_options(config.title, config.window, move || {
        let win = current_window();
        config.settings.apply_all();
        config.settings.bind_accent(config.base_theme_json);
        remember_window_placement_with_key(
            win.clone(),
            config.window_storage_key,
            config.window.min_width,
            config.window.min_height,
        );
        setup(win, config.settings)
    })
}

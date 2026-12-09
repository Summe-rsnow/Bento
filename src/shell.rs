//! Desktop shell infrastructure: hidden title bar window setup, appearance
//! switching, close-to-tray handling, system tray helpers, and global notice toasts.

use std::cell::RefCell;
use std::path::Path;
use std::process::Command;
use std::rc::Rc;
use std::time::Duration;

use nsh_base::{button as base_button, theme};
use nsh_core::desktop::{
    ProgressState, TitleBarOptions, TitleBarStyle, WindowAttributes, WindowKind, WindowMode,
    WindowPlacement, WindowProgress,
};
use nsh_core::element::desktop::{
    current_window, on_reopen, quit, title_bar, window, MenuItem, Window, WindowRef,
};
use nsh_core::prelude::*;
use nsh_core::storage::Storage;
use serde::{Deserialize, Serialize};

pub use nsh_core::desktop::{ProgressState as WindowProgressState, QuitMode, WindowProgress as DesktopWindowProgress};
pub use nsh_core::element::desktop::{on_app_quit, set_quit_mode};

/// Registers a synchronous cleanup callback that runs when the application begins quitting
/// (backed by [`on_app_quit`]). Ideal for deterministically restoring system state (such as
/// `hosts`) or shutting down background services and worker processes before exit.
pub fn register_quit_cleanup(cleanup: impl Fn() + 'static) {
    on_app_quit(move || {
        cleanup();
        std::future::ready(())
    });
}

pub use crate::autostart::{
    autostart_enabled, has_silent_launch_arg, init_autostart, init_autostart_for_test,
    init_autostart_with_args, is_silent_launch, refresh_autostart,
    set_global_autostart_enabled as set_autostart_enabled, AUTOSTART_SILENT_ARG,
};
pub use crate::i18n::{bento_locale, set_bento_locale, BentoLocale};

use crate::i18n::{self, CopyKey};
use crate::ui::{
    action, checkbox_labeled, focus_ring, icon_action_with_tip, icons, modal_dialog,
    notice_toast, radio_option_labeled, radius, segmented_icon_reactive, toggle_switch_labeled,
    toolbar_separator, ButtonKind, IconKind, ValueTone, MOTION_FAST_MS,
};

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

    on_app_quit(move || {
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
    is_silent_launch()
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
/// Deduplicated per window id so calling both [`desktop_window`] and [`bind_close_handler`]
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
/// [`remember_window_placement`], [`bind_close_handler`], and [`set_window_progress`]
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

/// Builds a draggable hidden-title-bar frame reserving native window-button insets.
pub fn title_bar_shell(
    height: f32,
    left: impl IntoElement,
    center: impl IntoElement,
    right: impl IntoElement,
) -> View {
    view()
        .window_drag(true)
        .flex_row()
        .items_center()
        .gap_3()
        .h(move || px(title_bar().top.0.max(height)))
        .pl(move || px(title_bar().left.0 + 16.0))
        .pr(move || px(title_bar().right.0 + 16.0))
        .border_b_1()
        .border_color(move || theme().border)
        .child(view().flex_shrink_0().flex_row().items_center().gap_2().child(left))
        .child(view().flex_1().min_w(px(0.0)).flex_row().items_center().child(center))
        .child(
            view()
                .window_drag(false)
                .flex_shrink_0()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(right),
        )
}

/// Builds the non-interactive brand lockup (mark, name, and version pill) for a title bar.
pub fn title_bar_brand(meta: crate::AppMeta) -> impl IntoElement {
    view()
        .flex_shrink_0()
        .flex_row()
        .items_center()
        .gap_2()
        .child((meta.brand_mark)(20.0))
        .child(
            text(meta.name)
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(move || theme().foreground),
        )
        .child(
            view()
                .px(px(6.0))
                .py(px(2.0))
                .rounded(px(6.0))
                .bg(move || theme().muted)
                .child(
                    text(format!("v{}", meta.version))
                        .text_xs()
                        .tabular_nums()
                        .text_color(move || theme().muted_foreground),
                ),
        )
}

/// Builds the brand lockup with a clickable version pill that opens the About dialog.
pub fn title_bar_brand_clickable(
    meta: crate::AppMeta,
    on_about: impl Fn() + 'static,
) -> impl IntoElement {
    view()
        .flex_shrink_0()
        .flex_row()
        .items_center()
        .gap_2()
        .child((meta.brand_mark)(22.0))
        .child(
            text(meta.name)
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(move || theme().foreground),
        )
        .child(
            view().window_drag(false).child(
                base_button()
                    .on_press(on_about)
                    .accessibility_label(move || {
                        SharedString::from(i18n::about_app(bento_locale(), meta.name))
                    })
                    .px_2()
                    .h(px(22.0))
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(move || theme().muted)
                    .hover(|s| s.bg(move || theme().accent))
                    .active(|s| s.scale(0.96))
                    .transition_transform()
                    .duration(MOTION_FAST_MS)
                    .focus_visible(focus_ring)
                    .child(
                        text(format!("v{}", meta.version))
                            .text_xs()
                            .tabular_nums()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(move || theme().muted_foreground),
                    ),
            ),
        )
}

/// Builds the title-bar About icon button with a live update tooltip and unread badge dot.
pub fn about_icon_button(
    meta: crate::AppMeta,
    available_version: impl Fn() -> Option<String> + Copy + 'static,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    view()
        .relative()
        .child(icon_action_with_tip(
            IconKind::Secondary,
            icons::INFO,
            move || SharedString::from(i18n::tr(bento_locale(), CopyKey::About)),
            move || {
                let loc = bento_locale();
                SharedString::from(match available_version() {
                    Some(version) => i18n::about_update_available(loc, &version),
                    None => i18n::about_app_version(loc, meta.name, meta.version),
                })
            },
            || false,
            on_press,
        ))
        .child(when(move || available_version().is_some(), || {
            view()
                .absolute()
                .top(px(-2.0))
                .right(px(-2.0))
                .w(px(8.0))
                .h(px(8.0))
                .rounded_full()
                .bg(move || theme().primary)
        }))
}

/// User-selected color scheme (`system`, `light`, or `dark`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
}

impl ThemeMode {
    /// Parses a persisted string key (`"light"`, `"dark"`, or `"system"`) into [`ThemeMode`].
    pub fn from_key(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "light" => Self::Light,
            "dark" => Self::Dark,
            _ => Self::System,
        }
    }

    /// Stable lowercase key used when persisting [`ThemeMode`] in preferences.
    pub fn as_key(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    /// Converts this preference to NSH's [`Appearance`].
    pub fn to_appearance(self) -> Appearance {
        match self {
            Self::System => Appearance::System,
            Self::Light => Appearance::Light,
            Self::Dark => Appearance::Dark,
        }
    }

    /// Applies this color scheme to the active NSH surface.
    pub fn apply(self) {
        set_color_scheme(self.to_appearance());
    }

    /// Human-readable label in the active [`BentoLocale`] used for tooltips and accessibility.
    pub fn label(self) -> &'static str {
        self.localized_label(crate::i18n::bento_locale_untracked())
    }

    /// Human-readable label in `locale`.
    pub fn localized_label(self, locale: BentoLocale) -> &'static str {
        i18n::theme_mode_label(locale, self)
    }
}

/// Standard 3-segment appearance switcher (`System` / `Light` / `Dark`).
pub fn theme_mode_segmented(
    current: impl Fn() -> ThemeMode + Copy + 'static,
    on_change: impl Fn(ThemeMode) + Copy + 'static,
) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .gap(px(2.0))
        .p(px(2.0))
        .rounded(radius)
        .border_1()
        .border_color(move || theme().border)
        .bg(move || theme().muted)
        .child(segmented_icon_reactive(
            move || current() == ThemeMode::System,
            icons::MONITOR,
            move || ThemeMode::System.localized_label(bento_locale()),
            move || on_change(ThemeMode::System),
        ))
        .child(segmented_icon_reactive(
            move || current() == ThemeMode::Light,
            icons::SUN,
            move || ThemeMode::Light.localized_label(bento_locale()),
            move || on_change(ThemeMode::Light),
        ))
        .child(segmented_icon_reactive(
            move || current() == ThemeMode::Dark,
            icons::MOON,
            move || ThemeMode::Dark.localized_label(bento_locale()),
            move || on_change(ThemeMode::Dark),
        ))
}

/// Renders `[actions] | [theme_mode_segmented]` in a horizontal row (`gap(px(6.0))`),
/// guaranteeing the theme switcher always stays on the far right of the title bar.
pub fn title_bar_right_with_theme(
    actions: impl IntoElement,
    current_theme: impl Fn() -> ThemeMode + Copy + 'static,
    on_theme_change: impl Fn(ThemeMode) + Copy + 'static,
) -> impl IntoElement {
    view()
        .window_drag(false)
        .flex_shrink_0()
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .child(actions)
        .child(toolbar_separator())
        .child(theme_mode_segmented(current_theme, on_theme_change))
}

/// Action taken when the user clicks the main window's close button.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CloseBehavior {
    /// Prompt the user each time (default).
    #[default]
    Ask,
    /// Hide the main window to the system tray.
    Tray,
    /// Quit the application cleanly.
    Exit,
}

impl CloseBehavior {
    /// Parses a persisted string key (`"tray"`, `"exit"`/`"quit"`, or `"ask"`) into [`CloseBehavior`].
    pub fn from_key(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "tray" => Self::Tray,
            "exit" | "quit" => Self::Exit,
            _ => Self::Ask,
        }
    }

    /// Stable lowercase key used when persisting [`CloseBehavior`] in preferences.
    pub fn as_key(self) -> &'static str {
        match self {
            Self::Ask => "ask",
            Self::Tray => "tray",
            Self::Exit => "exit",
        }
    }

    /// Human-readable label in the active [`BentoLocale`] for tray menus and settings.
    pub fn label(self) -> &'static str {
        self.localized_label(crate::i18n::bento_locale_untracked())
    }

    /// Human-readable label in `locale`.
    pub fn localized_label(self, locale: BentoLocale) -> &'static str {
        i18n::close_behavior_label(locale, self)
    }
}

/// Installs the standard close-button handler on `window` and ensures `on_reopen`
/// restores and focuses `window` when relaunched via `singleInstance`.
pub fn bind_close_handler(
    window: WindowRef,
    get_behavior: impl Fn() -> CloseBehavior + 'static,
    on_ask: impl Fn() + 'static,
) {
    bind_reopen_handler(window.clone());
    let win = window.clone();
    window.on_close_press(move |_reason| match get_behavior() {
        CloseBehavior::Ask => {
            win.focus();
            on_ask();
        }
        CloseBehavior::Tray => {
            flush_registered_window_placement(&win);
            win.hide();
        }
        CloseBehavior::Exit => {
            flush_registered_window_placement(&win);
            quit();
        }
    });
}

/// Builds the standard system tray submenu for switching [`CloseBehavior`].
pub fn close_behavior_submenu(
    current: CloseBehavior,
    on_change: impl Fn(CloseBehavior) + Copy + 'static,
) -> MenuItem {
    let locale = bento_locale();
    MenuItem::submenu(
        i18n::tr(locale, CopyKey::CloseBehaviorSubmenu),
        [
            MenuItem::new(CloseBehavior::Ask.localized_label(locale))
                .checked(current == CloseBehavior::Ask)
                .on_select(move || on_change(CloseBehavior::Ask)),
            MenuItem::new(CloseBehavior::Tray.localized_label(locale))
                .checked(current == CloseBehavior::Tray)
                .on_select(move || on_change(CloseBehavior::Tray)),
            MenuItem::new(CloseBehavior::Exit.localized_label(locale))
                .checked(current == CloseBehavior::Exit)
                .on_select(move || on_change(CloseBehavior::Exit)),
        ],
    )
}

/// Builds a checkable system tray menu item for toggling launch-at-login (`开机自启`).
pub fn autostart_menu_item(enabled: bool, on_toggle: impl Fn(bool) + 'static) -> MenuItem {
    MenuItem::new(i18n::tr(bento_locale(), CopyKey::AutostartLabel))
        .checked(enabled)
        .on_select(move || on_toggle(!enabled))
}

/// Builds a checkable system tray menu item wired to the global [`init_autostart`] controller.
pub fn autostart_tray_item() -> MenuItem {
    autostart_menu_item(autostart_enabled(), set_autostart_enabled)
}

/// Renders the standard non-draggable title-bar `开机自启` toggle switch wired to the global
/// [`init_autostart`] controller.
pub fn title_bar_autostart_toggle() -> impl IntoElement {
    let autostart_label = move || SharedString::from(i18n::tr(bento_locale(), CopyKey::AutostartLabel));
    view()
        .window_drag(false)
        .flex_shrink_0()
        .flex_row()
        .items_center()
        .child(toggle_switch_labeled(
            autostart_enabled,
            autostart_label,
            Some(autostart_label.into_reactive()),
            set_autostart_enabled,
        ))
}

/// Modal dialog asking whether clicking close should minimize to tray or quit,
/// with an optional "不再提示" checkbox that persists the chosen [`CloseBehavior`].
pub fn confirm_close_dialog(
    open_sig: Signal<bool>,
    window: WindowRef,
    app_name: &'static str,
    on_choose_behavior: impl Fn(CloseBehavior) + 'static,
) -> impl IntoElement {
    let chosen_tray = signal(true);
    let remember = signal(false);
    let cancel = move || open_sig.set(false);
    let confirm = move || {
        let to_tray = chosen_tray.get_untracked();
        let save_choice = remember.get_untracked();
        open_sig.set(false);
        if save_choice {
            on_choose_behavior(if to_tray {
                CloseBehavior::Tray
            } else {
                CloseBehavior::Exit
            });
        }
        flush_registered_window_placement(&window);
        if to_tray {
            window.hide();
        } else {
            quit();
        }
    };

    modal_dialog(
        400.0,
        cancel,
        view()
            .gap_4()
            .child(
                view()
                    .gap_1()
                    .child(
                        text(move || i18n::close_dialog_title(bento_locale(), app_name))
                            .text_base()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(move || theme().foreground),
                    )
                    .child(
                        text(move || i18n::tr(bento_locale(), CopyKey::CloseDialogPrompt))
                            .text_xs()
                            .text_color(move || theme().muted_foreground),
                    ),
            )
            .child(
                view()
                    .gap_2()
                    .child(radio_option_labeled(
                        move || chosen_tray.get(),
                        move || i18n::tr(bento_locale(), CopyKey::CloseDialogTrayTitle),
                        move || i18n::tr(bento_locale(), CopyKey::CloseDialogTrayDesc),
                        move || i18n::tr(bento_locale(), CopyKey::CloseDialogTrayTitle),
                        move || chosen_tray.set(true),
                    ))
                    .child(radio_option_labeled(
                        move || !chosen_tray.get(),
                        move || i18n::tr(bento_locale(), CopyKey::CloseDialogExitTitle),
                        move || i18n::close_dialog_exit_desc(bento_locale(), app_name),
                        move || i18n::tr(bento_locale(), CopyKey::CloseDialogExitTitle),
                        move || chosen_tray.set(false),
                    )),
            )
            .child(checkbox_labeled(
                move || remember.get(),
                || false,
                move || i18n::tr(bento_locale(), CopyKey::CloseDialogRememberShort),
                move || i18n::tr(bento_locale(), CopyKey::CloseDialogRememberFull),
                move |next| remember.set(next),
            ))
            .child(
                view()
                    .flex_row()
                    .justify_end()
                    .gap_2()
                    .child(action(
                        ButtonKind::Secondary,
                        move || i18n::tr(bento_locale(), CopyKey::Cancel),
                        cancel,
                    ))
                    .child(action(
                        ButtonKind::Primary,
                        move || i18n::tr(bento_locale(), CopyKey::Confirm),
                        confirm,
                    )),
            ),
    )
}

/// Severity tone of a transient toast notice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeTone {
    Info,
    Ok,
    Warn,
    Bad,
}

impl NoticeTone {
    /// Maps this tone to its semantic indicator color.
    pub fn color(self) -> AdaptiveColor {
        match self {
            Self::Info => theme().muted_foreground,
            Self::Ok => ValueTone::Ok.color(),
            Self::Warn => ValueTone::Warn.color(),
            Self::Bad => ValueTone::Bad.color(),
        }
    }

    /// Default auto-dismiss lifetime (`6s` for errors, `3s` otherwise).
    pub fn ttl(self) -> Duration {
        match self {
            Self::Bad => Duration::from_secs(6),
            _ => Duration::from_secs(3),
        }
    }
}

/// A single transient feedback notice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub text: String,
    pub tone: NoticeTone,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct NoticeState {
    notice: Option<Notice>,
    seq: u64,
}

/// Reactive controller for global or component-scoped floating notice toasts.
#[derive(Clone, Copy)]
pub struct NoticeCenter {
    state: Signal<NoticeState>,
}

impl NoticeCenter {
    /// Creates a new locally owned notice center for the current component scope.
    pub fn new() -> Self {
        Self {
            state: signal(NoticeState::default()),
        }
    }

    /// Returns the surface-global notice center (safe to call from stores, listeners, and tasks).
    pub fn global() -> Self {
        Self {
            state: global::<NoticeState>(),
        }
    }

    /// Shows a notice with the given tone, incrementing the sequence counter.
    pub fn notify(&self, text: impl Into<String>, tone: NoticeTone) {
        let notice = Notice {
            text: text.into(),
            tone,
        };
        self.state.update(|s| {
            s.notice = Some(notice);
            s.seq = s.seq.wrapping_add(1);
        });
    }

    /// Shows an informational notice.
    pub fn notify_info(&self, text: impl Into<String>) {
        self.notify(text, NoticeTone::Info);
    }

    /// Shows a success notice.
    pub fn notify_ok(&self, text: impl Into<String>) {
        self.notify(text, NoticeTone::Ok);
    }

    /// Shows a warning notice.
    pub fn notify_warn(&self, text: impl Into<String>) {
        self.notify(text, NoticeTone::Warn);
    }

    /// Shows an error notice (auto-dismisses after 6s).
    pub fn notify_bad(&self, text: impl Into<String>) {
        self.notify(text, NoticeTone::Bad);
    }

    /// Returns the currently active notice (tracked where read).
    pub fn current(&self) -> Option<Notice> {
        self.state.with(|s| s.notice.clone())
    }

    /// Returns the monotonic sequence number of the latest notice.
    pub fn seq(&self) -> u64 {
        self.state.with(|s| s.seq)
    }

    /// Clears the active notice immediately.
    pub fn clear(&self) {
        self.state.update(|s| s.notice = None);
    }

    /// Clears the active notice only if `seq` still matches the latest notice.
    pub fn clear_if_seq(&self, seq: u64) {
        self.state.update(|s| {
            if s.seq == seq {
                s.notice = None;
            }
        });
    }

    /// Installs the reactive auto-dismiss effect (`3s` for ok/info/warn, `6s` for bad).
    pub fn install_auto_dismiss(&self) {
        let center = *self;
        effect(move || {
            if let Some(notice) = center.current() {
                let seq = center.seq();
                let task = set_timeout(notice.tone.ttl(), move || center.clear_if_seq(seq));
                cleanup(move || task.cancel());
            }
        });
    }

    /// Renders the bottom-centered floating [`notice_toast`] overlay when `visible()` is true
    /// and a notice is active.
    pub fn overlay(&self, visible: impl Fn() -> bool + Copy + 'static) -> impl IntoElement {
        let center = *self;
        when(
            move || visible() && center.current().is_some(),
            move || {
                view()
                    .absolute()
                    .bottom(px(16.0))
                    .left(px(16.0))
                    .right(px(16.0))
                    .items_center()
                    .z_index(10)
                    .pointer_events(PointerEvents::BoxNone)
                    .child(notice_toast(
                        move || center.current().map(|n| n.text).unwrap_or_default(),
                        move || {
                            center
                                .current()
                                .map(|n| n.tone.color())
                                .unwrap_or_else(|| theme().muted_foreground)
                        },
                        move || center.clear(),
                    ))
            },
        )
    }
}

impl Default for NoticeCenter {
    fn default() -> Self {
        Self::new()
    }
}

/// Returns `true` when running on a mobile OS (Android or iOS).
pub fn is_mobile_platform() -> bool {
    matches!(
        os(),
        nsh_core::platform::Os::Android | nsh_core::platform::Os::Ios
    )
}

pub use crate::responsive::{effective_safe_insets, LayoutMetrics, SafeInsets, ViewportClass};

#[cfg(not(target_os = "windows"))]
fn open_with_system_launcher(path: &Path) -> std::io::Result<()> {
    #[cfg(target_os = "macos")]
    {
        Command::new("open").arg(path).spawn().map(|_| ())
    }
    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open").arg(path).spawn().map(|_| ())
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    {
        let _ = path;
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "System file launcher is not available on this platform",
        ))
    }
}

/// Opens a local directory in the system file manager.
///
/// Uses OS commands instead of `nsh_core::open_url` (which rejects Windows drive-letter paths in NSH 0.6.1).
pub fn open_directory(path: &Path) -> std::io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        Command::new("explorer").arg(path).spawn().map(|_| ())
    }
    #[cfg(not(target_os = "windows"))]
    {
        open_with_system_launcher(path)
    }
}

/// Opens a local file (e.g. `manifest.json`) in the default editor/viewer.
pub fn open_local_file(path: &Path) -> std::io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        Command::new("cmd")
            .args(["/c", "start", "", &path.to_string_lossy()])
            .creation_flags(0x0800_0000)
            .spawn()
            .map(|_| ())
    }
    #[cfg(not(target_os = "windows"))]
    {
        open_with_system_launcher(path)
    }
}

/// Reveals and selects `path` in the system file manager (falling back to opening its
/// containing directory when `path` is a root or cannot be selected directly).
pub fn reveal_in_file_manager(path: &Path) -> std::io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;

        if path.as_os_str().is_empty() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "cannot reveal an empty path",
            ));
        }
        if let Some(raw_arg) = windows_select_raw_arg(path) {
            Command::new("explorer")
                .raw_arg(raw_arg)
                .spawn()
                .map(|_| ())
        } else if let Some(dir) = windows_fallback_dir(path) {
            Command::new("explorer").arg(dir).spawn().map(|_| ())
        } else {
            Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("path does not exist: {}", path.display()),
            ))
        }
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open").arg("-R").arg(path).spawn().map(|_| ())
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        let dir = linux_reveal_dir(path);
        Command::new("xdg-open").arg(dir).spawn().map(|_| ())
    }
}

#[cfg(any(target_os = "windows", test))]
fn windows_select_raw_arg(path: &Path) -> Option<String> {
    if path.as_os_str().is_empty() || path.file_name().is_none() {
        return None;
    }
    let raw = path.to_string_lossy();
    if raw.contains('"') || !path.exists() {
        return None;
    }
    let normalized = raw.replace('/', "\\");
    Some(format!("/select,\"{normalized}\""))
}

#[cfg(any(target_os = "windows", test))]
fn windows_fallback_dir(path: &Path) -> Option<&Path> {
    if path.file_name().is_none() && !path.as_os_str().is_empty() {
        return Some(path);
    }
    let mut cur = path.parent();
    while let Some(dir) = cur {
        if !dir.as_os_str().is_empty() && dir.is_dir() {
            return Some(dir);
        }
        cur = dir.parent();
    }
    None
}

#[cfg(any(all(not(target_os = "windows"), not(target_os = "macos")), test))]
fn linux_reveal_dir(path: &Path) -> &Path {
    match path.parent() {
        Some(parent) if parent.as_os_str().is_empty() => Path::new("."),
        Some(parent) => parent,
        None => path,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nsh_core::desktop::WindowMode;

    fn make_placement(x: f32, y: f32, w: f32, h: f32) -> WindowPlacement {
        WindowPlacement::new(
            WindowMode::Normal,
            Bounds::new(point(px(x), px(y)), size(px(w), px(h))),
        )
    }

    #[test]
    fn theme_mode_key_round_trips() {
        for mode in [ThemeMode::System, ThemeMode::Light, ThemeMode::Dark] {
            assert_eq!(ThemeMode::from_key(mode.as_key()), mode);
        }
        assert_eq!(ThemeMode::from_key(" Light "), ThemeMode::Light);
        assert_eq!(ThemeMode::from_key("DARK"), ThemeMode::Dark);
        assert_eq!(ThemeMode::from_key("unknown"), ThemeMode::System);
        assert_eq!(ThemeMode::from_key(""), ThemeMode::System);
    }

    #[test]
    fn close_behavior_key_round_trips() {
        for behavior in [CloseBehavior::Ask, CloseBehavior::Tray, CloseBehavior::Exit] {
            assert_eq!(CloseBehavior::from_key(behavior.as_key()), behavior);
        }
        assert_eq!(CloseBehavior::from_key("quit"), CloseBehavior::Exit);
        assert_eq!(CloseBehavior::from_key(" TRAY "), CloseBehavior::Tray);
        assert_eq!(CloseBehavior::from_key("QUIT"), CloseBehavior::Exit);
        assert_eq!(CloseBehavior::from_key("unexpected"), CloseBehavior::Ask);
        assert_eq!(CloseBehavior::from_key(""), CloseBehavior::Ask);
    }

    #[test]
    fn validates_window_placement_bounds_and_minimums() {
        assert!(is_valid_window_placement(
            &make_placement(100.0, 80.0, 960.0, 640.0),
            820.0,
            540.0
        ));
        // Negative origin coordinates (secondary monitor left/above primary) are valid if finite.
        assert!(is_valid_window_placement(
            &make_placement(-1200.0, -40.0, 820.0, 540.0),
            820.0,
            540.0
        ));
        // Below minimum width or height.
        assert!(!is_valid_window_placement(
            &make_placement(0.0, 0.0, 819.0, 540.0),
            820.0,
            540.0
        ));
        assert!(!is_valid_window_placement(
            &make_placement(0.0, 0.0, 820.0, 539.0),
            820.0,
            540.0
        ));
        // Zero / negative dimensions.
        assert!(!is_valid_window_placement(
            &make_placement(0.0, 0.0, 0.0, 0.0),
            0.0,
            0.0
        ));
        assert!(!is_valid_window_placement(
            &make_placement(0.0, 0.0, -100.0, 600.0),
            0.0,
            0.0
        ));
        // Non-finite values.
        assert!(!is_valid_window_placement(
            &make_placement(f32::NAN, 0.0, 900.0, 600.0),
            820.0,
            540.0
        ));
        assert!(!is_valid_window_placement(
            &make_placement(0.0, f32::INFINITY, 900.0, 600.0),
            820.0,
            540.0
        ));
        assert!(!is_valid_window_placement(
            &make_placement(0.0, 0.0, f32::INFINITY, 600.0),
            820.0,
            540.0
        ));
        assert!(!is_valid_window_placement(
            &make_placement(0.0, 0.0, 900.0, f32::NAN),
            820.0,
            540.0
        ));
    }

    #[test]
    fn windows_reveal_formats_select_arg_and_handles_roots() {
        let dir = std::env::temp_dir();
        let file = dir.join("bento_reveal_probe.txt");
        std::fs::write(&file, b"ok").expect("create temp probe file");
        let raw = windows_select_raw_arg(&file).expect("raw /select arg");
        assert!(raw.starts_with("/select,\""));
        assert!(raw.ends_with('"'));
        assert!(!raw["/select,".len()..].contains('/'));
        let _ = std::fs::remove_file(&file);

        // Existing path with forward slashes gets normalized to backslashes.
        let forward_path_str = file.to_string_lossy().replace('\\', "/");
        std::fs::write(&file, b"ok").expect("recreate temp probe file");
        let raw_forward =
            windows_select_raw_arg(Path::new(&forward_path_str)).expect("normalized /select arg");
        assert!(raw_forward.starts_with("/select,\""));
        assert!(!raw_forward["/select,".len()..].contains('/'));
        let _ = std::fs::remove_file(&file);

        // Missing file inside an existing parent directory falls back to the parent directory.
        let missing = dir.join("bento_missing_probe_99999.txt");
        assert_eq!(windows_select_raw_arg(&missing), None);
        assert_eq!(windows_fallback_dir(&missing), Some(dir.as_path()));

        assert_eq!(windows_select_raw_arg(Path::new("")), None);
        #[cfg(windows)]
        {
            assert_eq!(windows_select_raw_arg(Path::new("C:\\")), None);
            assert_eq!(
                windows_fallback_dir(Path::new("C:\\")),
                Some(Path::new("C:\\"))
            );
        }
        #[cfg(not(windows))]
        {
            assert_eq!(windows_select_raw_arg(Path::new("/")), None);
            assert_eq!(
                windows_fallback_dir(Path::new("/")),
                Some(Path::new("/"))
            );
        }
        assert_eq!(linux_reveal_dir(Path::new("file.txt")), Path::new("."));
        assert_eq!(
            linux_reveal_dir(Path::new("/tmp/test/file.txt")),
            Path::new("/tmp/test")
        );
    }
}

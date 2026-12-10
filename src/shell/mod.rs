//! Desktop shell infrastructure: hidden title bar window setup, appearance
//! switching, close-to-tray handling, system tray helpers, and global notice toasts.

mod launcher;
mod mobile;
mod notice;
#[cfg(test)]
mod tests;
mod title_bar;
mod tray;
mod window;

use nsh_core::prelude::os;

pub use launcher::*;
pub use mobile::*;
pub use notice::*;
pub use title_bar::*;
pub use tray::*;
pub use window::*;

pub use nsh_core::desktop::{
    ProgressState as WindowProgressState, QuitMode, WindowProgress as DesktopWindowProgress,
};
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
pub use crate::responsive::{
    bottom_scroll_clearance, bottom_scroll_clearance_or, effective_safe_insets,
    page_horizontal_padding, LayoutMetrics, SafeInsets, ViewportClass,
};

/// Returns `true` when running on a mobile OS (Android or iOS).
pub fn is_mobile_platform() -> bool {
    matches!(
        os(),
        nsh_core::platform::Os::Android | nsh_core::platform::Os::Ios
    )
}

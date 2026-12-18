//! Desktop shell infrastructure: hidden title bar window setup, appearance
//! switching, close-to-tray handling, system tray helpers, and global notice toasts.

mod launcher;
#[cfg(feature = "mobile")]
mod mobile;
mod modes;
mod notice;
#[cfg(test)]
mod tests;
#[cfg(feature = "desktop")]
mod title_bar;
#[cfg(feature = "tray")]
mod tray;
#[cfg(feature = "desktop")]
mod window;

use nsh_core::prelude::os;

pub use launcher::*;
#[cfg(feature = "mobile")]
pub use mobile::*;
pub use modes::{CloseBehavior, ThemeMode};
pub use notice::*;
#[cfg(feature = "desktop")]
pub use title_bar::*;
#[cfg(feature = "tray")]
pub use tray::*;
#[cfg(feature = "desktop")]
pub use window::*;

#[cfg(feature = "desktop")]
pub use nsh_core::desktop::{
    ProgressState as WindowProgressState, QuitMode, WindowProgress as DesktopWindowProgress,
};
#[cfg(feature = "desktop")]
pub use nsh_core::element::desktop::{on_app_quit, set_quit_mode};

/// Registers a synchronous cleanup callback that runs when the application begins quitting
/// (backed by [`on_app_quit`]). Ideal for deterministically restoring system state (such as
/// `hosts`) or shutting down background services and worker processes before exit.
#[cfg(feature = "desktop")]
pub fn register_quit_cleanup(cleanup: impl Fn() + 'static) {
    on_app_quit(move || {
        cleanup();
        std::future::ready(())
    });
}

#[cfg(feature = "autostart")]
pub use crate::autostart::{
    AUTOSTART_SILENT_ARG, autostart_enabled, has_silent_launch_arg, init_autostart,
    init_autostart_for_test, init_autostart_with_args, is_silent_launch, refresh_autostart,
    set_global_autostart_enabled as set_autostart_enabled,
};
pub use crate::i18n::{BentoLocale, bento_locale, set_bento_locale};
pub use crate::responsive::{
    LayoutMetrics, SafeInsets, ViewportClass, bottom_scroll_clearance, bottom_scroll_clearance_or,
    effective_safe_insets, page_horizontal_padding,
};

/// Returns `true` when running on a mobile OS (Android or iOS).
pub fn is_mobile_platform() -> bool {
    matches!(
        os(),
        nsh_core::platform::Os::Android | nsh_core::platform::Os::Ios
    )
}

/// Attaches mouse side-button (`AuxClickButton::Back` / `AuxClickButton::Forward`)
/// navigation handlers onto `container` via NSH 0.10.0 `on_aux_click`.
pub fn bind_aux_navigation(
    container: nsh_core::prelude::View,
    on_back: impl Fn() + 'static,
    on_forward: impl Fn() + 'static,
) -> nsh_core::prelude::View {
    use nsh_core::prelude::{AuxClickButton, AuxClickEvent, Interactive};
    container.on_aux_click(move |ev: &AuxClickEvent| match ev.button {
        AuxClickButton::Back => on_back(),
        AuxClickButton::Forward => on_forward(),
        _ => {}
    })
}

/// Attaches a horizontal scroll view with soft edge fade (`fadingEdgeLength`) so
/// horizontal chips/tabs never hard-clip at container bounds.
pub fn horizontal_fading_scroll(edge_len: f32) -> nsh_core::prelude::Scroll {
    use nsh_core::FadingEdge;
    use nsh_core::prelude::{Scrollable, px, scroll};
    scroll()
        .horizontal()
        .scrollbar(false)
        .fading_edge_length(move || FadingEdge::both(px(edge_len.max(0.0))))
}

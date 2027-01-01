//! Bento: shared Native Shell (NSH) UI component library and desktop shell
//! infrastructure for Wonton, Sundae, Ramen, and companion desktop tools.

#[cfg(feature = "autostart")]
pub mod autostart;
pub mod format;
pub mod fs;
pub mod hotkey;
pub mod i18n;
#[cfg(feature = "keymap")]
pub mod keymap;
pub mod motion;
pub mod notifications;
pub mod responsive;
pub mod settings_store;
pub mod shell;
pub mod system_status;
pub mod testing;
pub mod theme_accent;
pub mod ui;
pub mod updater;

#[cfg(feature = "autostart")]
pub use autostart::{
    AUTOSTART_SILENT_ARG, AutoStartConfig, has_silent_launch_arg, is_silent_launch,
};
pub use format::{ps_single_quote, sanitize_filename_segment};
pub use i18n::{
    BentoLocale, LocaleCatalog, bento_locale, bento_locale_untracked, set_bento_locale,
};
pub use settings_store::{AppSettingsData, AppSettingsStore};
pub use updater::AppMeta;

/// The standard Bento Light/Dark semantic theme definition (`theme.json`).
pub const DEFAULT_THEME_JSON: &str = include_str!("../theme.json");

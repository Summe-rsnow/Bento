//! Cross-platform appearance and window close behavior preference enums.

use nsh_core::prelude::*;
use serde::{Deserialize, Serialize};

use crate::i18n::{self, BentoLocale};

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
